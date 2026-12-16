const number = new Intl.NumberFormat("de-DE", { maximumFractionDigits: 1 });

/** Speicher in GB zu 1024³ Byte, so wie Windows und Modellseiten ihn angeben. */
export function bytes(n: number): string {
  if (n >= 1024 ** 3) return `${number.format(n / 1024 ** 3)} GB`;
  if (n >= 1024 ** 2) return `${number.format(n / 1024 ** 2)} MB`;
  return `${number.format(n / 1024)} KB`;
}

export function count(n: number): string {
  if (n >= 1e9) return `${number.format(n / 1e9)} Mrd.`;
  if (n >= 1e6) return `${number.format(n / 1e6)} Mio.`;
  return number.format(n);
}

/** 75 wird zu „1:15“. */
export function clock(seconds: number): string {
  const whole = Math.floor(seconds);
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, "0")}`;
}

export const fileName = (path: string) => path.split(/[\\/]/).pop() ?? path;

export const decimal = (n: number) => number.format(n);
