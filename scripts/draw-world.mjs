import sharp from "sharp";
import { geoEquirectangular, geoPath } from "d3-geo";
import { feature, mesh } from "topojson-client";
import atlas from "world-atlas/countries-50m.json" with { type: "json" };
import { elevation, loadElevation } from "./elevation.mjs";

await loadElevation();

const width = 3420,
  height = 1350;
const scale = 9;
const project = geoEquirectangular()
  .scale((scale * 180) / Math.PI)
  .translate([width / 2, 87 * scale]);
const path = geoPath(project).digits(1);
const continents = feature(atlas, atlas.objects.land);
const borders = mesh(atlas, atlas.objects.countries, (a, b) => a !== b);
const coast = path(continents);
const svg = (content) =>
  Buffer.from(
    `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">${content}</svg>`,
  );
const mask = await sharp(svg(`<path fill="white" d="${coast}"/>`))
  .extractChannel("alpha")
  .raw()
  .toBuffer();
const blur = (sigma) =>
  sharp(mask, { raw: { width, height, channels: 1 } })
    .blur(sigma)
    .greyscale()
    .raw()
    .toBuffer();
const [surf, shelf, deep] = await Promise.all([blur(4), blur(16), blur(48)]);
let seed = 41;
function random() {
  seed = (seed * 16807) % 2147483647;
  return seed / 2147483647;
}
const gridSize = 512;
const noiseGrid = Float32Array.from({ length: gridSize ** 2 }, random);
const sample = (x, y) => noiseGrid[(y % gridSize) * gridSize + (x % gridSize)];
function noise(x, y, size) {
  const u = x / size,
    v = y / size;
  const i = Math.floor(u),
    j = Math.floor(v);
  return (
    (sample(i, j) * (1 - u + i) + sample(i + 1, j) * (u - i)) * (1 - v + j) +
    (sample(i, j + 1) * (1 - u + i) + sample(i + 1, j + 1) * (u - i)) * (v - j)
  );
}
const clamp = (t) => Math.max(0, Math.min(1, t));
const mix = (a, b, t) => a.map((n, i) => n + (b[i] - n) * clamp(t));
const sea = [3, 93, 158],
  bay = [0, 151, 192],
  reef = [57, 210, 210],
  foam = [236, 249, 245];
const grass = [166, 197, 173],
  forest = [60, 145, 116],
  sand = [235, 206, 149],
  ice = [222, 234, 232];
const mountain = [173, 161, 142],
  peak = [252, 252, 243];
const slope = 0.18;
const raw = { width, height, channels: 3 };
const pixels = Buffer.alloc(width * height * raw.channels);
for (let y = 0; y < height; y++) {
  for (let x = 0; x < width; x++) {
    const id = y * width + x;
    const lng = x / scale - 190,
      lat = 87 - y / scale;
    const detail =
      noise(x, y, 3) * 0.1 +
      noise(x, y, 7) * 0.14 +
      noise(x, y, 17) * 0.2 +
      noise(x, y, 42) * 0.24 +
      noise(x, y, 105) * 0.32 -
      0.5;
    const tropical = clamp(1 - Math.abs(lat) / 40);
    let color = mix(
      sea,
      bay,
      (deep[id] / 97) * (1 + detail * 2) + tropical * 0.18,
    );
    color = mix(color, reef, (shelf[id] / 112) * (0.58 + tropical + detail));
    color = mix(color, foam, surf[id] / 114);
    let light = 0;
    if (mask[id]) {
      const arid = Math.min(
        Math.abs(lat - 24) + (lng < -20 || lng > 60 ? 22 : 0),
        Math.abs(lat + 25) + (lng > 110 ? 3 : 20),
      );
      let land = mix(grass, forest, tropical + detail * 2);
      land = mix(land, sand, (16 - arid) / 9 + detail);
      land = mix(
        land,
        ice,
        (lat - 57) / 15 + detail + (lng > -70 && lng < -20 && lat > 56 ? 1 : 0),
      );
      const z = elevation(lng, lat);
      const gradient =
        elevation(lng + slope, lat - slope) -
        elevation(lng - slope, lat + slope);
      light = Math.tanh(gradient / 670) * 65 * clamp(z / 500);
      land = mix(land, mountain, (z - 900) / 1200);
      land = mix(land, peak, (z - 2300) / 2200 + detail * 0.4);
      if (lng > -70 && lng < -20 && lat > 59) land = mix(land, ice, 0.87);
      land = mix(land, [255, 246, 213], (211 - surf[id]) / 135);
      color = mix(color, land, mask[id] / 255);
    }
    const grain = (random() - 0.5) * (mask[id] ? 12 : 4);
    const relief =
      (mask[id] ? light + detail * 68 + (detail > 0.1 ? 10 : 0) : detail * 16) +
      grain;
    const fade = clamp(Math.min(x, width - x, y, height - y) / 70);
    for (let i = 0; i < 3; i++)
      pixels[3 * id + i] = Math.round(
        Math.max(
          0,
          Math.min(255, sea[i] + (color[i] + relief - sea[i]) * fade),
        ),
      );
  }
}

// Decorative street grids are clipped to land. They don't define the playable routes.
const towns = [];
let streets = "",
  highways = "";
for (let i = 0; i < 2000; i++) {
  const x = Math.floor(random() * width),
    y = Math.floor(random() * height);
  if (
    mask[y * width + x] < 255 ||
    y < 235 ||
    elevation(x / scale - 190, 87 - y / scale) > 1200 ||
    random() > y / 400
  )
    continue;
  const size = Math.round(random() * 9) + 3;
  const block = size * 2;
  let roads = "";
  for (let offset = 0; offset <= block; offset += 5)
    roads += `M0 ${offset}h${block}M${offset} 0v${block}`;
  streets += `<g transform="translate(${x} ${y}) rotate(${Math.round(random() * 90)}) translate(-${size} -${size})"><rect width="${block}" height="${block}" rx="4" fill="#c6c3c6"/><path d="${roads}" fill="none" stroke="#525762" stroke-width=".7"/></g>`;
  const neighbors = towns
    .map(([a, b]) => ({ a, b, d: Math.hypot(x - a, y - b) }))
    .filter((n) => n.d < 145)
    .sort((a, b) => a.d - b.d);
  for (const { a, b } of neighbors.slice(0, 3)) {
    const mx = Math.round((x + a) / 2 + random() * 30 - 15),
      my = Math.round((y + b) / 2 + random() * 30 - 15);
    if (mask[my * width + mx]) highways += `M${x} ${y}Q${mx} ${my} ${a} ${b}`;
  }
  towns.push([x, y]);
}
const lines = svg(`<clipPath id="land"><path d="${coast}"/></clipPath>
  <g clip-path="url(#land)">
    <g opacity=".77">${streets}</g>
    <path d="${highways}" fill="none" stroke="#40434a" stroke-width="1.25" opacity=".66"/>
    <path d="${path(borders)}" fill="none" stroke="#2c3b3e" stroke-width="1.8" opacity=".79"/>
  </g><path d="${coast}" fill="none" stroke="#f8f6df" stroke-width="1.6"/>`);
await sharp(pixels, { raw })
  .composite([{ input: lines }])
  .webp({ quality: 90 })
  .toFile("public/world.webp");
