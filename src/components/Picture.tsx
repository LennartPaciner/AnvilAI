import { useEffect, useRef, useState } from "react";
import { api } from "../api";

interface Props {
  /** Pfad eines gewählten Bildes oder Name eines erzeugten. */
  source: string;
  created?: boolean;
  label: string;
  /** Text, wenn sich das Bild nicht lesen lässt. */
  failed: string;
  /** Längste Seite in Pixeln. Vorschauen brauchen nicht die volle Auflösung. */
  limit?: number;
}

/** Zeichnet ein Bild. Die Oberfläche hat keinen Dateizugriff, deshalb kommen die Daten vom Kern. */
export function Picture({ source, created = false, label, failed, limit = Infinity }: Props) {
  // Merkt sich die Quelle, damit ein Fehler nicht auch für das nächste Bild gilt.
  const [broken, setBroken] = useState<string | null>(null);
  const canvas = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    let current = true;
    const show = async () => {
      const data = await (created ? api.readMedia("image", source) : api.readImage(source));
      const image = await createImageBitmap(new Blob([data]));
      const target = canvas.current;
      if (current && target) {
        const scale = Math.min(1, limit / Math.max(image.width, image.height));
        target.width = Math.max(1, Math.round(image.width * scale));
        target.height = Math.max(1, Math.round(image.height * scale));
        target.getContext("2d")?.drawImage(image, 0, 0, target.width, target.height);
      }
      image.close();
    };
    show().then(
      () => current && setBroken(null),
      () => current && setBroken(source),
    );
    return () => {
      current = false;
    };
  }, [source, created, limit]);

  if (broken === source) return <span className="muted small">{failed}</span>;
  return <canvas ref={canvas} role="img" aria-label={label} />;
}
