// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-23
// ---
const storageKey = "gutla.favorites";

function readStoredFavorites(): string[] {
  try {
    const raw = window.localStorage.getItem(storageKey);
    return raw ? (JSON.parse(raw) as string[]) : [];
  } catch {
    return [];
  }
}

function writeStoredFavorites(symbols: string[]) {
  try {
    window.localStorage.setItem(storageKey, JSON.stringify(symbols));
  } catch {
    return;
  }
}

export function getFavorites(): string[] {
  return readStoredFavorites();
}

export function isFavorite(symbol: string): boolean {
  return readStoredFavorites().includes(symbol);
}

export function toggleFavorite(symbol: string): string[] {
  const current = readStoredFavorites();
  const next = current.includes(symbol) ? current.filter((entry) => entry !== symbol) : [...current, symbol];
  writeStoredFavorites(next);
  return next;
}
