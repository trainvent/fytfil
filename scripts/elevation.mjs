import { mkdir, readFile, writeFile } from "node:fs/promises";
import sharp from "sharp";

const base = "https://s3.amazonaws.com/elevation-tiles-prod/terrarium";
const cache = "build/elevation";
const zoom = 3,
  size = 256,
  count = 2 ** zoom,
  span = size * count;
const heights = new Float32Array(span * span);

async function loadTile(x, y) {
  const local = `${cache}/${zoom}-${x}-${y}.png`;
  let data;
  try {
    data = await readFile(local);
  } catch (error) {
    if (error.code !== "ENOENT") throw error;
    const url = `${base}/${zoom}/${x}/${y}.png`;
    const response = await fetch(url);
    if (!response.ok) throw new Error(`${url}: ${response.status}`);
    data = Buffer.from(await response.arrayBuffer());
    await writeFile(local, data);
  }
  const bytes = await sharp(data).removeAlpha().raw().toBuffer();
  for (let i = 0; i < size * size; i++) {
    const index =
      (y * size + Math.floor(i / size)) * span + x * size + (i % size);
    heights[index] =
      bytes[3 * i] * 256 + bytes[3 * i + 1] + bytes[3 * i + 2] / 256 - 32768;
  }
}

export async function loadElevation() {
  await mkdir(cache, { recursive: true });
  for (let y = 0; y < count; y++) {
    await Promise.all(Array.from({ length: count }, (_, x) => loadTile(x, y)));
  }
}

export function elevation(lng, lat) {
  const x = (lng / 360 + 0.5) * span;
  const y =
    (0.5 - Math.asinh(Math.tan((lat * Math.PI) / 180)) / (2 * Math.PI)) * span;
  const i = Math.floor(y) * span + Math.floor(x);
  const a = x % 1,
    b = y % 1;
  if (x < 0 || x >= span - 1 || y < 0 || y >= span - 1) return 0;
  return (
    (heights[i] * (1 - a) + heights[i + 1] * a) * (1 - b) +
    (heights[i + span] * (1 - a) + heights[i + span + 1] * a) * b
  );
}
