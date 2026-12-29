import { expect, test } from "@playwright/test";
import {
  type Action,
  type Game,
  available,
  cities,
  globalShare,
  play,
  result,
  rules,
  startGame,
} from "../app/game";

const berlin = 4;
const actions: Action[] = ["festival", "tour", "canteen"];

test("only reachable cities can act and passive spread travels one hop", () => {
  const game = startGame(berlin);
  expect(play(game, 1, "festival")).toBe(game);
  expect(play(game, berlin, "tour")).toBe(game);
  const after = play(game, berlin, "festival");
  expect(after.support).toEqual([0, 0, 0, 0, 16, 0, 0, 0, 0, 0]);
  const connected = play(after, berlin, "festival");
  expect(connected.support).toEqual([0, 1, 0, 0, 27, 1, 0, 1, 1, 0]);
  expect(play(connected, berlin, "tour").support).toEqual([
    0, 5, 0, 0, 27, 5, 0, 5, 5, 0,
  ]);
  expect(game.yearsPlayed).toBe(0);
});

test("canteens are permanent, cannot stack and count in the opening year", () => {
  const game = play(startGame(berlin), berlin, "canteen");
  expect(game.support[berlin]).toBe(7);
  expect(play(game, berlin, "canteen")).toBe(game);
  expect(play(game, berlin, "festival").support[berlin]).toBe(20);
});

test("a limited campaign can lose, even with 100 percent locally", () => {
  let game = startGame(0);
  for (let year = 0; year < rules.years; year++) {
    game = play(game, 0, available(game, 0, "festival") ? "festival" : "tour");
  }
  expect(game.yearsPlayed).toBe(30);
  expect(game.support[0]).toBe(100);
  expect(result(game)).toBe("lost");
  expect(play(game, 1, "festival")).toBe(game);
});

test("every starting city has a winning strategy", () => {
  function score(game: Game) {
    const horizon = Math.min(10, rules.years - game.yearsPlayed);
    const annualGain = game.canteens.filter(Boolean).length * rules.canteen;
    return globalShare(game) * cities.length + annualGain * horizon;
  }
  for (const [id, city] of cities.entries()) {
    let game = startGame(id);
    for (let i = 0; i < rules.years && result(game) === "playing"; i++) {
      const options = cities.flatMap((_, j) =>
        actions.map((action) => play(game, j, action)),
      );
      game = options.sort((a, b) => score(b) - score(a))[0];
    }
    expect(result(game), city.name).toBe("won");
    expect(Math.max(...game.support)).toBeLessThanOrEqual(100);
    expect(play(game, id, "tour")).toBe(game);
  }
});
