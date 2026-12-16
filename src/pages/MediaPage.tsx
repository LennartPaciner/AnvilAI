import { t } from "../i18n";

export function GalleryPage() {
  return (
    <div className="empty">
      <h1>{t("media.gallery")}</h1>
      <p>{t("media.galleryText")}</p>
    </div>
  );
}
