/** The page holds a file and its result in memory. The command line tool has no limit. */
export const FILE_LIMIT = 512 * 1024 * 1024;

const TAR_MARK_POSITION = 257;

export function saveFile(content: Blob | string, name: string): void {
  const blob = typeof content === "string" ? new Blob([content]) : content;
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.click();
  // The browser reads the address after this function returns.
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

export function formatSize(bytes: number): string {
  if (bytes < 1000) return `${bytes} bytes`;
  const units = ["KB", "MB", "GB"];
  let size = bytes / 1000;
  let unit = 0;
  while (size >= 999.5 && unit < units.length - 1) {
    size /= 1000;
    unit++;
  }
  return `${size < 10 ? size.toFixed(1) : Math.round(size)} ${units[unit]}`;
}

/** The name of an opened file: without `.age`, and `.tar` for a folder. */
export async function openedName(protectedName: string, content: Blob) {
  const name = /.\.age$/i.test(protectedName)
    ? protectedName.slice(0, -".age".length)
    : `opened-${protectedName}`;
  const mark = await content.slice(TAR_MARK_POSITION, TAR_MARK_POSITION + 5).text();
  const isFolder = mark === "ustar" && !/\.tar$/i.test(name);
  return { name: isFolder ? `${name}.tar` : name, isFolder };
}

/** A name that every system accepts for a file. */
export function toFileName(name: string): string {
  return name.replace(/[^\p{L}\p{N}]+/gu, "-").replace(/^-+|-+$/g, "") || "arke";
}
