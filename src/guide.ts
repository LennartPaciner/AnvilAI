// Inhalte der Info-Seite. Reine Texte und Adressen, die App ruft davon nichts ab.
// Modelle und Größen veralten schnell: bei Änderungen GUIDE_DATE mitziehen.

export const GUIDE_DATE = "16.12.2026";

export interface GuideLink {
  label: string;
  url: string;
}

export interface GuideModel {
  name: string;
  /** Größe der empfohlenen Datei, ohne Zusatzteile. */
  size: string;
  text: string;
  links: GuideLink[];
}

export interface GuideSection {
  title: string;
  text?: string[];
  list?: string[];
  links?: GuideLink[];
}

export interface GuideTopic {
  id: "general" | "text" | "image" | "video";
  sections: GuideSection[];
  modelsText?: string;
  models?: GuideModel[];
  /** Vertiefung zu einzelnen Modellen, steht unter der Modellliste. */
  more?: GuideSection[];
}

const HF = "https://huggingface.co";
const H3 = `${HF}/Comfy-Org/MiniMax-H3/blob/main`;

export const GUIDE: GuideTopic[] = [
  {
    id: "general",
    sections: [
      {
        title: "Was ist lokale KI?",
        text: [
          "Das Modell läuft auf deinem eigenen PC statt auf dem Server eines Anbieters. Eingaben und Ergebnisse bleiben auf dem Gerät, es gibt keine laufenden Kosten, und es geht ohne Internet.",
          "Dafür bestimmt deine Hardware, welche Modelle laufen und wie schnell. Große Cloud-Modelle sind meist stärker.",
        ],
      },
      {
        title: "Wie geht das?",
        list: [
          "Modelldatei im Browser herunterladen. AnvilAI lädt selbst nichts herunter.",
          "Unter „Modelle“ den Ordner mit der Datei hinzufügen.",
          "Unter „Einstellungen“ einmalig eine Engine auswählen. Sie ist das Programm, das Modelle ausführt.",
          "Modell auswählen, Vorschlag prüfen und laden.",
        ],
        links: [
          {
            label: "Engine für Textmodelle (llama.cpp)",
            url: "https://github.com/ggml-org/llama.cpp/releases",
          },
        ],
      },
      {
        title: "Welche Größe passt zu meinem PC?",
        text: [
          "Entscheidend ist der Speicher der Grafikkarte (VRAM). Am schnellsten läuft ein Modell, das ganz hineinpasst. Plane zur Dateigröße 1 bis 3 GB Reserve ein.",
          "Ist das Modell größer, kann ein Teil in den Arbeitsspeicher (RAM) ausweichen. Das funktioniert, ist aber deutlich langsamer. Deine Werte stehen unten in der Statusleiste.",
        ],
      },
      {
        title: "Wichtige Begriffe",
        list: [
          "Parameter: die gelernten Werte eines Modells. 9B bedeutet 9 Milliarden.",
          "Quantisierung: verkleinert ein Modell durch gröbere Werte, z. B. Q4, int8 oder fp8. Spart viel Speicher und kostet etwas Qualität.",
          "GGUF: Dateiformat für quantisierte Modelle. Textmodelle brauchen in AnvilAI dieses Format.",
          "safetensors: verbreitetes Format für Bild- und Videomodelle.",
          "Text-Encoder und VAE: Zusatzteile von Bild- und Videomodellen. Der eine versteht den Prompt, der andere erzeugt aus den Rechenwerten das sichtbare Bild.",
          "LoRA: kleine Zusatzdatei, die einem Modell einen Stil, ein Motiv oder mehr Tempo beibringt.",
        ],
      },
      {
        title: "Vor dem Herunterladen",
        list: [
          "Nur aus bekannten Quellen laden und safetensors oder GGUF bevorzugen. Ältere Formate wie .ckpt und .pt können Schadcode enthalten.",
          "Ergebnisse prüfen. Auch gute Modelle erfinden Fakten.",
        ],
      },
    ],
  },
  {
    id: "text",
    sections: [
      {
        title: "Was ist das?",
        text: [
          "Ein Sprachmodell beantwortet Fragen, schreibt, übersetzt, fasst zusammen und programmiert. In AnvilAI nutzt du es im Chat.",
        ],
      },
      {
        title: "Wie geht das?",
        text: [
          "Das Modell zerlegt deinen Text in Token, also Wortteile, und sagt Stück für Stück das nächste passende voraus. Der Kontext begrenzt, wie viel Text es dabei gleichzeitig im Blick hat.",
        ],
        list: [
          "GGUF-Modell laden und „Zum Chat“ wählen.",
          "Aufgabe klar beschreiben: Ziel, Zielgruppe, Länge und Format nennen.",
          "Im Systemprompt festlegen, wie sich das Modell grundsätzlich verhalten soll.",
          "Temperatur niedrig für sachliche, höher für freiere Antworten.",
        ],
      },
      {
        title: "Welche Variante nehmen?",
        text: [
          "Q4_K_M ist ein guter Startpunkt. Q5 und Q6 sind etwas genauer und größer. Meist bringt ein größeres Modell in Q4 mehr als ein kleines in voller Genauigkeit.",
          "MoE-Modelle erkennst du an Namen wie 35B-A3B. Sie rechnen pro Token nur mit einem kleinen Teil ihrer Parameter und bleiben deshalb oft auch dann brauchbar schnell, wenn ein Teil im RAM liegt.",
        ],
      },
    ],
    modelsText: "Alle als GGUF. Die Größe gilt für Q4_K_M.",
    models: [
      {
        name: "Qwen3.5 9B",
        size: "5,7 GB",
        text: "Guter Einstieg ab 8 GB VRAM, mit 12 GB bleibt viel Platz für langen Kontext.",
        links: [{ label: "Hugging Face", url: `${HF}/unsloth/Qwen3.5-9B-GGUF` }],
      },
      {
        name: "Gemma 4 12B",
        size: "7,1 GB",
        text: "Etwas größer, passt gut auf Karten mit 12 GB VRAM.",
        links: [{ label: "Hugging Face", url: `${HF}/unsloth/gemma-4-12b-it-GGUF` }],
      },
      {
        name: "Qwen3.8 27B",
        size: "16,6 GB",
        text: "Für 24 GB VRAM. Mit 12 GB liegt ein Teil im RAM, dann antwortet es spürbar langsamer.",
        links: [{ label: "Hugging Face", url: `${HF}/unsloth/Qwen3.8-27B-GGUF` }],
      },
      {
        name: "Qwen4 35B-A3B",
        size: "35,2 GB in 2 Dateien",
        text: "MoE-Modell vom Dezember 2026 für PCs mit viel RAM, etwa 64 GB. Beide Dateien in denselben Ordner legen. Braucht eine aktuelle Version von llama.cpp.",
        links: [{ label: "Hugging Face", url: `${HF}/unsloth/Qwen4-35B-A3B-GGUF` }],
      },
    ],
  },
  {
    id: "image",
    sections: [
      {
        title: "Was ist das?",
        text: [
          "Ein Bildmodell erzeugt aus einer Beschreibung ein neues Bild. Viele können auch vorhandene Bilder verändern.",
          "Das geht auf der Seite „Bild“. Als Referenzbild gibst du dort ein vorhandenes Bild vor und wählst, was übernommen wird.",
        ],
      },
      {
        title: "Wie geht das?",
        text: [
          "Die meisten Bildmodelle starten mit Rauschen und entfernen es Schritt für Schritt, bis ein Bild zum Prompt entsteht.",
        ],
        list: [
          "Meist brauchst du drei Teile: Bildmodell, Text-Encoder und VAE. Auf der Seite „Bild“ steht, welche genau. Als Text-Encoder dient oft ein kleines Textmodell. Bei Stable Diffusion und SDXL steckt meist alles in einer Datei.",
          "Motiv, Umgebung, Licht, Bildausschnitt und Stil beschreiben.",
          "Schritte: mehr kosten Zeit und helfen nur bis zu einem Punkt. Turbo-Modelle brauchen oft nur 4 bis 8.",
          "Seed: der Startwert. Gleicher Seed und gleiche Einstellungen ergeben wieder nahezu dasselbe Bild.",
          "Mit kleiner Auflösung testen, erst das gute Ergebnis groß erzeugen.",
        ],
      },
      {
        title: "Was bringt ein Referenzbild?",
        text: [
          "Der Prompt kommt immer dazu. Die Seite „Bild“ zeigt nur, was dein Modell kann. Was noch fehlt, steht beim Modell auf der Seite „Modelle“.",
        ],
        list: [
          "Aufbau: Das neue Bild übernimmt Aufteilung und Farben. Geht mit fast jedem Modell.",
          "Stil: Nur der Look wird übernommen, zum Beispiel Aquarell. Krea 2 braucht dafür eine Style-LoRA und eine mmproj-Datei.",
          "Person: Dieselbe Person in einer neuen Szene. Krea 2 braucht dafür eine Identity-LoRA der Version 1 und die mmproj-Datei.",
          "Vorlage: Das Modell sieht sich mehrere Bilder an, und du beschreibst, was damit geschehen soll. Das können zum Beispiel Flux.2 und Qwen-Image-Edit.",
          "mmproj: eine kleine Zusatzdatei, mit der ein Textmodell Bilder versteht. Sie muss zum Text-Encoder passen.",
        ],
      },
    ],
    modelsText: "Die Größe gilt nur für das Bildmodell in int8. Text-Encoder und VAE kommen dazu.",
    models: [
      {
        name: "Z-Image Turbo",
        size: "6,2 GB",
        text: "Erste Empfehlung: schnell und klein genug für Karten mit 8 bis 12 GB VRAM.",
        links: [{ label: "Hugging Face", url: `${HF}/Comfy-Org/Z-Image-Turbo` }],
      },
      {
        name: "FLUX.3 Image Klein",
        size: "5,8 GB",
        text: "Erzeugt und bearbeitet Bilder. Der Download verlangt ein Konto bei Hugging Face.",
        links: [{ label: "Hugging Face", url: `${HF}/black-forest-labs/flux-3-image-klein-comfy` }],
      },
      {
        name: "Qwen-Image 2.1",
        size: "7,3 GB",
        text: "Auch als Turbo-Version mit weniger Schritten im selben Verzeichnis.",
        links: [{ label: "Hugging Face", url: `${HF}/Comfy-Org/Qwen-Image-2.1` }],
      },
      {
        name: "Stable Diffusion XL",
        size: "6,9 GB in fp16",
        text: "Älter und bei Prompts weniger genau, dafür mit sehr vielen LoRAs und Varianten. Text-Encoder und VAE sind schon enthalten.",
        links: [{ label: "Hugging Face", url: `${HF}/stabilityai/stable-diffusion-xl-base-1.0` }],
      },
    ],
  },
  {
    id: "video",
    sections: [
      {
        title: "Was ist das?",
        text: [
          "Ein Videomodell erzeugt kurze Clips aus Text, Bildern oder Referenzen. Einige Modelle liefern passenden Ton gleich mit.",
          "In AnvilAI geht das in einfacher Form unter „Video“. Dafür brauchst du das Programm sd-cli.exe aus stable-diffusion.cpp, das du in den Einstellungen auswählst. Mehr Möglichkeiten bietet z. B. ComfyUI.",
        ],
      },
      {
        title: "Wie geht das?",
        text: [
          "Das Prinzip ist dasselbe wie bei Bildern, nur entstehen viele zusammenhängende Einzelbilder. Deshalb brauchen Videos viel mehr Speicher und Zeit.",
        ],
        list: [
          "Text zu Video: nur ein Prompt. Einfach, aber am wenigsten steuerbar.",
          "Bild zu Video: ein Startbild gibt Aussehen und Aufbau vor. Das ist oft der beste Weg.",
          "Referenz zu Video: hält Gesichter, Stimmen oder Gegenstände gleich.",
          "Im Prompt auch Bewegung und Kamera beschreiben.",
          "Mit kurzen Clips in niedriger Auflösung anfangen.",
        ],
      },
    ],
    modelsText: "Die Größe gilt nur für das Videomodell. Text-Encoder und VAE kommen dazu.",
    models: [
      {
        name: "Wan 2.2 TI2V 5B",
        size: "3,4 GB (Q4_K_M)",
        text: "Leichter Einstieg für Text und Bild zu Video. Passt gut in 12 GB VRAM, erzeugt keinen Ton.",
        links: [{ label: "Hugging Face", url: `${HF}/QuantStack/Wan2.2-TI2V-5B-GGUF` }],
      },
      {
        name: "LTX-2.5",
        size: "13,6 GB (Q4_K_M)",
        text: "Video mit Ton. Die Distilled-Version braucht weniger Schritte. Mit 12 GB VRAM liegt ein Teil im RAM.",
        links: [{ label: "Hugging Face", url: `${HF}/unsloth/LTX-2.5-GGUF` }],
      },
      {
        name: "MiniMax-H3",
        size: "21,0 GB (pruned int8)",
        text: "Großes Modell mit 33B Parametern für Video mit Ton. Braucht viel RAM. Details unten.",
        links: [
          { label: "Für ComfyUI", url: `${HF}/Comfy-Org/MiniMax-H3` },
          { label: "Original", url: `${HF}/MiniMaxAI/MiniMax-H3` },
          { label: "Lizenztext", url: `${HF}/MiniMaxAI/MiniMax-H3/blob/main/LICENSE` },
          { label: "Einzellizenz anfragen", url: "https://platform.minimax.io/h3-license" },
        ],
      },
    ],
    more: [
      {
        title: "MiniMax-H3: Alternative ohne Download",
        text: [
          "Der Anbieter betreibt das Modell auch als Cloud-Dienst, etwa über Hailuo AI oder die MiniMax-API. Diese Dienste laufen nicht offline und filtern Eingaben und Ergebnisse.",
        ],
        links: [{ label: "Hailuo AI", url: "https://hailuoai.video" }],
      },
      {
        title: "MiniMax-H3: Welche Variante?",
        list: [
          "FL2VA: für Text zu Video sowie Start- und Endbild. Für den Anfang die richtige Wahl.",
          "Ref2VA: für gleichbleibende Gesichter, Stimmen und Referenzclips.",
          "pruned int8_convrot (21,0 GB): Empfehlung für 12 GB VRAM und 64 GB RAM. Ein Teil liegt dabei im RAM.",
          "pruned fp8_scaled (21,0 GB): nur, wenn int8_convrot bei dir nicht läuft.",
          "pruned w6a8 (16,0 GB): wenn der Speicher nicht reicht, vermutlich mit etwas Qualitätsverlust.",
          "bf16 (66,3 GB): Originalgenauigkeit, für normale PCs zu groß.",
        ],
      },
      {
        title: "Video-Engine für AnvilAI",
        text: [
          "Lade unter „Assets“ die Datei mit „win-vulkan-x64“ im Namen herunter, entpacke sie und wähle sd-cli.exe in den Einstellungen aus.",
        ],
        links: [
          {
            label: "stable-diffusion.cpp",
            url: "https://github.com/leejet/stable-diffusion.cpp/releases",
          },
        ],
      },
      {
        title: "MiniMax-H3: Text-Encoder für AnvilAI",
        text: [
          "Der Text-Encoder im nvfp4-Format aus der Liste unten läuft nur in ComfyUI. Für AnvilAI brauchst du ihn als GGUF, z. B. mit Q4_K_M (18,2 GB). Die anderen Dateien bleiben gleich.",
        ],
        links: [{ label: "Hugging Face", url: `${HF}/leejet/MiniMax-H3-GGUF` }],
      },
      {
        title: "MiniMax-H3: Diese Dateien brauchst du",
        text: [
          "Zusammen rund 42 GB. Die ersten vier sind Pflicht, die Turbo-LoRA ist optional und senkt die Zahl der Schritte auf 8. In ComfyUI gehören sie in die gleichnamigen Ordner unter „models“.",
        ],
        links: [
          {
            label: "Videomodell FL2VA, 21,0 GB (diffusion_models)",
            url: `${H3}/diffusion_models/minimax_h3_fl2va_pruned_int8_convrot.safetensors`,
          },
          {
            label: "Text-Encoder, 15,7 GB (text_encoders)",
            url: `${H3}/text_encoders/qwen3vl_32b_minimax_h3_nvfp4_awq.safetensors`,
          },
          {
            label: "Video-VAE, 2,8 GB (vae)",
            url: `${H3}/vae/minimax_h3_video_vae_int8_convrot.safetensors`,
          },
          {
            label: "Audio-VAE, 0,6 GB (vae)",
            url: `${H3}/vae/minimax_h3_audio_vae_fp32.safetensors`,
          },
          {
            label: "Turbo-LoRA, 2,0 GB (loras)",
            url: `${H3}/loras/minimax_h3_fl2v_turbo_8step_v1.0_comfyui_bf16.safetensors`,
          },
          {
            label: "Anleitung für ComfyUI",
            url: "https://docs.comfy.org/tutorials/video/minimax/minimax-h3",
          },
        ],
      },
    ],
  },
];
