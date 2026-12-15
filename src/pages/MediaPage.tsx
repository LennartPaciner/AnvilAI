import { t } from "../i18n";
import { useStore } from "../state";

export function MediaPage({ kind }: { kind: "image" | "video" }) {
  const { models, go } = useStore();
  const count = models.filter((m) => m.kind === kind).length;
  return (
    <div className="empty">
      <h1>{t(`media.${kind}`)}</h1>
      <p>{t("media.text")}</p>
      <p className="muted">{t("media.models", { count })}</p>
      <button type="button" onClick={() => go("models")}>
        {t("chat.toModels")}
      </button>
    </div>
  );
}

export function GalleryPage() {
  return (
    <div className="empty">
      <h1>{t("media.gallery")}</h1>
      <p>{t("media.galleryText")}</p>
    </div>
  );
}
