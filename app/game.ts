export const rules = {
  target: 60,
  months: 18,
  initial: 5,
  spread: 20,
  festival: 18,
  canteen: 3,
  tour: 6,
  tourMinimum: 10,
  maximum: 100,
};

export const cities = [
  { name: "Vancouver", country: "Kanada", lng: -123, lat: 49 },
  { name: "New York", country: "USA", lng: -74, lat: 41 },
  { name: "Mexiko-Stadt", country: "Mexiko", lng: -99, lat: 19 },
  { name: "São Paulo", country: "Brasilien", lng: -47, lat: -24 },
  { name: "Berlin", country: "Deutschland", lng: 13, lat: 52 },
  { name: "Lagos", country: "Nigeria", lng: 3, lat: 6 },
  { name: "Kapstadt", country: "Südafrika", lng: 18, lat: -34 },
  { name: "Mumbai", country: "Indien", lng: 73, lat: 19 },
  { name: "Tokio", country: "Japan", lng: 140, lat: 36 },
  { name: "Sydney", country: "Australien", lng: 151, lat: -34 },
];

export const routes = [
  [0, 1],
  [0, 2],
  [1, 2],
  [1, 4],
  [2, 3],
  [3, 5],
  [3, 6],
  [4, 5],
  [4, 7],
  [4, 8],
  [5, 6],
  [5, 7],
  [6, 9],
  [7, 8],
  [7, 9],
  [8, 9],
];

export const neighbors = cities.map((_, id) =>
  routes.flatMap(([a, b]) => (a === id ? [b] : b === id ? [a] : [])),
);

export type Action = "festival" | "canteen" | "tour";
export type Game = {
  monthsPlayed: number;
  support: number[];
  gains: number[];
  canteens: boolean[];
};

export function startGame(id: number): Game {
  return {
    monthsPlayed: 0,
    gains: cities.map(() => 0),
    support: cities.map((_, i) => (i === id ? rules.initial : 0)),
    canteens: cities.map(() => false),
  };
}

export function globalShare(game: Game) {
  return game.support.reduce((sum, value) => sum + value, 0) / cities.length;
}

export function result(game: Game) {
  if (globalShare(game) >= rules.target) return "won";
  if (game.monthsPlayed >= rules.months) return "lost";
  return "playing";
}

export function available(game: Game, id: number, action: Action) {
  const local = game.support[id];
  if (!local || result(game) !== "playing") return false;
  if (action === "tour")
    return (
      local >= rules.tourMinimum &&
      neighbors[id].some((i) => game.support[i] < rules.maximum)
    );
  if (action === "canteen" && game.canteens[id]) return false;
  return local < rules.maximum;
}

export function play(game: Game, id: number, action: Action): Game {
  if (!available(game, id, action)) return game;
  const support = [...game.support];
  const canteens = [...game.canteens];
  if (action === "festival") support[id] += rules.festival;
  if (action === "canteen") canteens[id] = true;
  if (action === "tour") {
    for (const neighbor of neighbors[id]) support[neighbor] += rules.tour;
  }

  // Resolve every route against the same snapshot so a wave travels one hop per turn.
  const updated = support.map((value, i) => {
    const incoming = neighbors[i].filter(
      (j) => support[j] >= rules.spread,
    ).length;
    return Math.min(
      rules.maximum,
      value + incoming + (canteens[i] ? rules.canteen : 0),
    );
  });
  return {
    monthsPlayed: game.monthsPlayed + 1,
    canteens,
    support: updated,
    gains: updated.map((value, i) => value - game.support[i]),
  };
}
