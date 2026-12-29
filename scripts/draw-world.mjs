import sharp from "sharp";
import { geoEquirectangular, geoPath } from "d3-geo";
import { feature, mesh } from "topojson-client";
import atlas from "world-atlas/countries-50m.json" with { type: "json" };
import { elevation, loadElevation } from "./elevation.mjs";

await loadElevation();

const globe = process.argv.includes("--globe");
const scale = 9;
const north = globe ? 90 : 87;
const west = globe ? 180 : 190;
const width = west * 2 * scale;
const height = (globe ? 180 : 150) * scale;
const project = geoEquirectangular()
  .scale((scale * 180) / Math.PI)
  .translate([width / 2, north * scale]);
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
const sea = globe ? [8, 77, 146] : [3, 93, 158],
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
// The shader reads land coverage, terrain variation and ice extent separately.
const habitat = globe ? Buffer.alloc(pixels.length) : null;
const arcticEdge = 73;
const antarcticEdge = 63;
const iceMargin = 17;
const polarStart = 54;
const polarBlend = 15;
function polarDetail(lng, lat, detail) {
  const blend = clamp((Math.abs(lat) - polarStart) / polarBlend);
  if (!blend) return detail;
  // Sample on a polar plane so the pack ice doesn't stretch into spokes.
  const angle = (lng * Math.PI) / 180;
  const radius = (90 - Math.abs(lat)) * scale;
  const x = gridSize + radius * Math.cos(angle);
  const y = gridSize + radius * Math.sin(angle);
  const pack =
    noise(x, y, 5) * 0.25 +
    noise(x, y, 16) * 0.45 +
    noise(x, y, 44) * 0.3 -
    0.5;
  return detail + (pack - detail) * blend;
}
for (let y = 0; y < height; y++) {
  for (let x = 0; x < width; x++) {
    const id = y * width + x;
    const lng = x / scale - west,
      lat = north - y / scale;
    const detail =
      noise(x, y, 3) * 0.1 +
      noise(x, y, 7) * 0.14 +
      noise(x, y, 17) * 0.2 +
      noise(x, y, 42) * 0.24 +
      noise(x, y, 105) * 0.32 -
      0.5;
    const tropical = clamp(1 - Math.abs(lat) / 40);
    if (habitat) {
      const sheet = lng > -72 && lng < -20 && lat > 59 && mask[id] > 0;
      const edge = lat > 0 ? arcticEdge : antarcticEdge;
      const variation = polarDetail(lng, lat, detail);
      const cover = sheet ? 1 : (Math.abs(lat) - edge) / iceMargin + 0.2;
      habitat[3 * id] = mask[id];
      habitat[3 * id + 1] = Math.round(255 * clamp(0.5 + variation * 1.65));
      habitat[3 * id + 2] = Math.round(255 * clamp(cover + variation * 0.85));
    }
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
      if (globe && lat < -60) land = ice;
      else if (lng > -70 && lng < -20 && lat > 59) land = mix(land, ice, 0.87);
      land = mix(land, [255, 246, 213], (211 - surf[id]) / 135);
      color = mix(color, land, mask[id] / 255);
    }
    const grain = (random() - 0.5) * (mask[id] ? 12 : 4);
    const relief =
      (mask[id] ? light + detail * 68 + (detail > 0.1 ? 10 : 0) : detail * 16) +
      grain;
    const fade = globe ? 1 : clamp(Math.min(x, width - x, y, height - y) / 70);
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
    (globe && north - y / scale < -60) ||
    elevation(x / scale - west, north - y / scale) > 1200 ||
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
const landmarks = `<g transform="translate(${west * scale} ${north * scale}) scale(${scale} ${-scale})">
  <g stroke="#463326" stroke-width=".34" fill="#caa37e">
    <path d="M94 40 Q97 42 100 39 T105 37 L110 40 113 39 116 41 120 40" fill="none" stroke-width="1.1"/>
    <path d="M94 40 Q97 42 100 39 T105 37 L110 40 113 39 116 41 120 40" fill="none" stroke="#f4d2a4" stroke-width=".48"/>
    ${[
      [94, 40],
      [100, 39],
      [105, 37],
      [110, 40],
      [116, 41],
      [120, 40],
    ]
      .map(
        ([x, y]) =>
          `<path transform="translate(${x} ${y})" d="M-1 0 H1 V1.6 L0 2.3 -1 1.6Z"/>`,
      )
      .join("")}
  </g>
  ${[
    [29, 30],
    [32, 29],
    [34, 30],
  ]
    .map(
      (
        [x, y],
        i,
      ) => `<g transform="translate(${x} ${y}) scale(${1 - i * 0.17})">
    <path fill="#9d6834" stroke="#52361d" stroke-width=".2" d="M-1.6 0 L0 2.6 1.6 0 0 -.5Z"/>
    <path fill="#fff3bc" d="M-1.5 0 L0 2.5 0 -.4Z"/></g>`,
    )
    .join("")}
</g>`;
const lines = svg(`<clipPath id="land"><path d="${coast}"/></clipPath>
  <g clip-path="url(#land)">
    <g opacity=".77">${streets}</g>
    <path d="${highways}" fill="none" stroke="#40434a" stroke-width="1.25" opacity=".66"/>
    <path d="${path(borders)}" fill="none" stroke="#2c3b3e" stroke-width="1.8" opacity=".79"/>
  </g><path d="${coast}" fill="none" stroke="#f8f6df" stroke-width="1.6"/>${globe ? landmarks : ""}`);
await sharp(pixels, { raw })
  .composite([{ input: lines }])
  .webp({ quality: 90 })
  .toFile(globe ? "game/assets/globe.webp" : "public/world.webp");
if (habitat) {
  await sharp(habitat, { raw })
    .resize(width / 2)
    .webp({ lossless: true })
    .toFile("game/assets/habitat.webp");
}
