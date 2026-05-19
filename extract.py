import json
import glob
import sys
import os

project_dir = "/home/mirana/Documents/Projects/multilingual-automatic-speech-recognition"
out_dir = "/home/mirana/Documents/Projects/portfolio"

for f in glob.glob(os.path.join(project_dir, "*.ipynb")):
    try:
        with open(f, "r", encoding="utf-8") as file:
            nb = json.load(file)
        
        base_name = os.path.basename(f)
        out_name = os.path.join(out_dir, base_name.replace(".ipynb", "_summary.txt"))
        
        with open(out_name, "w", encoding="utf-8") as out:
            for cell in nb.get("cells", []):
                if cell["cell_type"] == "markdown":
                    out.write("--- MARKDOWN ---\n")
                    out.write("".join(cell.get("source", [])))
                    out.write("\n\n")
                elif cell["cell_type"] == "code":
                    out.write("--- CODE ---\n")
                    out.write("".join(cell.get("source", [])))
                    out.write("\n\n")
        print(f"Extracted {base_name} to {out_name}")
    except Exception as e:
        print(f"Error reading {f}: {e}")
