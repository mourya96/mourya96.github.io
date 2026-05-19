---
title = "Building a Hybrid Multilingual ASR Pipeline: Whisper meets Indic-Conformer"
date = "2026-05-19"
tags = ["ML", "Speech Recognition", "Whisper", "Indic-Conformer"]
cover = "images/hybrid-asr.jpg"
summary = "How I built a robust Multilingual Automatic Speech Recognition (ASR) system combining the zero-shot capabilities of Whisper Turbo with the specialized accuracy of Indic-Conformer for Indian languages."
---

# Building a Hybrid Multilingual ASR Pipeline: Whisper meets Indic-Conformer

Working with multilingual audio data is always a challenge, especially when mixing high-resource languages like English with linguistically complex, morphologically rich languages like Tamil and Hindi. 

Recently, I set out to build an Automatic Speech Recognition (ASR) pipeline that could accurately transcribe a mixed corpus of English, Hindi, and Tamil audio. What started as a straightforward Whisper fine-tuning task evolved into a hybrid architecture leveraging the best of both open-source ecosystems.

Here's a deep dive into the data, the training process, and the final inference architecture.

## 1. Data Exploration & Linguistic Analysis

Before throwing models at the problem, I needed to understand the dataset. Using `librosa` and `pandas`, I built an EDA pipeline to analyze the speech rates, audio durations, and character distributions across the three languages.

```python
def detect_language(text):
    if not isinstance(text, str): return 'unknown'
    if re.search(r'[஀-௿]', text): return 'Tamil'
    if re.search(r'[-ॿ]', text): return 'Hindi'
    return 'English/Latin'
```

A few key insights emerged from the audio analysis:
- **Speech Rate Variations**: The characters-per-second rate varied significantly. Tamil and Hindi exhibited denser character packing per second of audio compared to English, primarily due to their syllabic and agglutinative nature.
- **Duration**: Most audio clips were nicely bounded, making them perfect for sequence-to-sequence models without requiring complex chunking strategies.

## 2. Fine-Tuning Whisper Large v3 Turbo

My baseline model was `openai/whisper-large-v3-turbo`. It's fast, capable, and zero-shot performance is solid, but it still struggles with code-switching and specific regional accents in Indic languages.

I set up a training pipeline using HuggingFace's `Seq2SeqTrainer`. Handling speech data collators can be tricky since inputs (mel-spectrograms) and labels (token IDs) require completely different padding strategies. 

```python
@dataclass
class DataCollatorSpeechSeq2SeqWithPadding:
    processor: Any
    decoder_start_token_id: int
    dtype = torch.bfloat16

    def __call__(self, features):
        input_features = [{"input_features": f["input_features"]} for f in features]
        batch = self.processor.feature_extractor.pad(input_features, return_tensors="pt")
        batch["input_features"] = batch["input_features"].to(self.dtype)
        
        label_features = [{"input_ids": f["labels"]} for f in features]
        labels_batch = self.processor.tokenizer.pad(label_features, return_tensors="pt")

        # Ignore padding in loss computation
        labels = labels_batch["input_ids"].masked_fill(labels_batch.attention_mask.ne(1), -100)
        
        # Strip BOS token if present
        if (labels[:, 0] == self.decoder_start_token_id).all().cpu().item():
            labels = labels[:, 1:]

        batch["labels"] = labels
        return batch
```

To fit the 800M parameter model on a single GPU, I leveraged **bfloat16 precision** and **gradient checkpointing** alongside a modest batch size of 4 with gradient accumulation. The model fine-tuned for 5 epochs, optimizing directly for Word Error Rate (WER) using the `evaluate` library.

## 3. The Hybrid Inference Architecture

During inference, I noticed an interesting pattern. While the fine-tuned Whisper model was excellent at English and decent at Hindi, it still occasionally hallucinated or struggled with complex Tamil phonetics.

This led to the "Aha!" moment: **Why not use Whisper for what it's best at, and route Indic languages to a specialized model?**

Enter `ai4bharat/indic-conformer-600m-multilingual`. This model is explicitly trained on thousands of hours of Indian language data and consistently outperforms generic models on Indic speech.

I designed a two-stage hybrid inference pipeline:
1. **First Pass (Whisper)**: Pass the audio through the fine-tuned Whisper model to generate an initial transcription.
2. **Language Routing**: Run a fast regex-based language detection on Whisper's output text.
3. **Second Pass (Indic-Conformer Fallback)**: If the detected language is English (`eng`), we keep the Whisper transcription. If it's Hindi (`hi`) or Tamil (`ta`), we discard the Whisper output and pass the raw audio into the `indic-conformer` using the `rnnt` decoding strategy.

```python
# First Pass: Whisper
predicted_ids = model_inf.generate(input_features, max_new_tokens=444, num_beams=5)
transcription = processor.batch_decode(predicted_ids, skip_special_tokens=True)[0].strip()

# Language Routing
lang = detect_language(transcription)

# Second Pass: Indic-Conformer Fallback
if lang != "eng":
    wav = torch.tensor(audio).unsqueeze(0)
    transcription = indic_conformer_model(wav, lang, "rnnt").strip()
```

## The Results

This hybrid approach gave me the best of both worlds. I retained Whisper's world-class English transcription and robust tokenization pipeline, while drastically reducing the Word Error Rate (WER) on Hindi and Tamil by routing them to the specialized Conformer model.

It proves that sometimes the best architecture isn't a single monolithic model, but a smart ensemble that routes tasks to domain experts.

Next steps? Experimenting with seamless code-switching transcription (e.g., Hinglish) and optimizing the Conformer inference latency!
