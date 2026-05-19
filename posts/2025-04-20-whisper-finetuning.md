---
title = "Fine-Tuning Whisper Large v3 Turbo for Multilingual ASR"
date = "2025-04-20"
tags = ["ML", "HuggingFace", "Speech Recognition", "Whisper"]
cover = "images/whisper-cover.jpg"
summary = "A deep dive into fine-tuning the 800M parameter Whisper Large v3 Turbo model on mixed English, Hindi, and Tamil audio data using bfloat16 and gradient checkpointing."
---

# Fine-Tuning Whisper Large v3 Turbo for Multilingual ASR

The plan was simple: take OpenAI's `whisper-large-v3-turbo` model and fine-tune it on a multilingual dataset to improve performance on specific regional accents and code-switching scenarios involving English, Hindi, and Tamil.

Here is a breakdown of the actual training pipeline, how I managed the data, and how to fit an 800M parameter model on a single GPU without resorting to LoRA or quantization.

## The Stack

- **Model**: `openai/whisper-large-v3-turbo` (800M parameters)
- **Framework**: HuggingFace `transformers` & `datasets`
- **Metrics**: Word Error Rate (WER) via `evaluate` and `jiwer`
- **Audio Processing**: `librosa`

## Handling the Multilingual Dataset

The dataset consisted of audio files accompanied by their true text transcriptions. To ensure balanced training, I first identified the language of each sample using a simple Unicode-based regex approach:

```python
def detect_language(text):
    if not isinstance(text, str): return 'unknown'
    if re.search(r'[\u0B80-\u0BFF]', text): return 'Tamil'
    if re.search(r'[\u0900-\u097F]', text): return 'Hindi'
    return 'English/Latin'
```

Once the dataset was annotated with language labels, I cast the language column to a `ClassLabel` and used it to perform a stratified 95/5 train-test split. This guaranteed that the minority languages were properly represented in both the training and evaluation sets.

## The Data Collator: Padding the Right Way

One of the trickiest parts of training sequence-to-sequence speech models is the data collator. The inputs (mel-spectrograms) and the labels (token IDs) have entirely different shapes and require different padding strategies.

Here is the custom collator that handles it:

```python
@dataclass
class DataCollatorSpeechSeq2SeqWithPadding:
    processor: Any
    decoder_start_token_id: int
    dtype = torch.bfloat16 if torch.cuda.is_bf16_supported() else torch.float16

    def __call__(self, features):
        # 1. Pad the audio inputs
        input_features = [{"input_features": f["input_features"]} for f in features]
        batch = self.processor.feature_extractor.pad(input_features, return_tensors="pt")
        batch["input_features"] = batch["input_features"].to(self.dtype)

        # 2. Pad the text labels
        label_features = [{"input_ids": f["labels"]} for f in features]
        labels_batch = self.processor.tokenizer.pad(label_features, return_tensors="pt")

        # 3. Replace padding tokens with -100 so the loss function ignores them
        labels = labels_batch["input_ids"].masked_fill(
            labels_batch.attention_mask.ne(1), -100
        )
        
        # 4. Strip the BOS token (decoder expects it to be added implicitly)
        if (labels[:, 0] == self.decoder_start_token_id).all().cpu().item():
            labels = labels[:, 1:]

        batch["labels"] = labels
        batch["attention_mask"] = labels_batch.attention_mask 
        return batch
```

The key insight here is replacing the padding tokens in the labels with `-100`. This tells PyTorch's CrossEntropyLoss to ignore these tokens, preventing the model from learning to predict "padding".

## Memory Optimization: Fitting 800M Parameters

Fine-tuning an 800M parameter model is memory intensive. Instead of using PEFT/LoRA or 8-bit quantization, I utilized full fine-tuning by leveraging native PyTorch memory optimizations:

```python
training_args = Seq2SeqTrainingArguments(
    output_dir="./whisper-large-finetuned",
    per_device_train_batch_size=4,
    gradient_accumulation_steps=2,
    learning_rate=3e-5,
    warmup_steps=50,
    num_train_epochs=5,
    
    # The magic memory savers:
    gradient_checkpointing=True,
    fp16=not torch.cuda.is_bf16_supported(),
    bf16=torch.cuda.is_bf16_supported(),
    
    # Evaluation config
    eval_strategy="steps",
    eval_steps=50,
    predict_with_generate=True,
    generation_max_length=444,
)
```

By combining **Gradient Checkpointing**, **Mixed Precision (bfloat16/fp16)**, and a modest batch size with **Gradient Accumulation**, the entire training process easily fit onto the GPU.

## Evaluation & Metrics

To track progress, I evaluated the model every 50 steps using Word Error Rate (WER). During evaluation, the model needs to ignore the `-100` padding tokens before decoding the predictions back to text:

```python
metric = evaluate.load("wer")

def compute_metrics(pred):
    pred_ids = pred.predictions
    label_ids = pred.label_ids
    
    # Replace -100 with the pad_token_id
    label_ids[label_ids == -100] = processor.tokenizer.pad_token_id
    
    pred_str = processor.batch_decode(pred_ids, skip_special_tokens=True)
    label_str = processor.batch_decode(label_ids, skip_special_tokens=True)
    
    wer_score = metric.compute(predictions=pred_str, references=label_str)
    return {"wer": wer_score}
```

## Takeaways

1. **Stratified Splitting is Crucial**: When dealing with multilingual data, ensure your train/eval splits maintain the language distribution.
2. **The Data Collator is Where Bugs Hide**: Incorrect padding or failing to strip the BOS token will derail the entire training process.
3. **Full Fine-Tuning is Possible**: With bfloat16 and gradient checkpointing, you don't always need LoRA to fine-tune sub-1B parameter models effectively.

The fine-tuned model showcased excellent transcription quality on English and Hindi, and formed the backbone of a robust multilingual pipeline. Next up: optimizing the inference pipeline and exploring fallback mechanisms for heavily localized languages.
