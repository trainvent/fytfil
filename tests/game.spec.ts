import { expect, test } from "@playwright/test";
import {
  type Action,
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
  expect(after.support).toEqual([0, 1, 0, 0, 23, 1, 0, 1, 1, 0]);
  expect(play(after, berlin, "tour").support).toEqual([
    0, 8, 0, 0, 23, 8, 0, 8, 8, 0,
  ]);
  expect(game.monthsPlayed).toBe(0);
});

test("canteens are permanent, cannot stack and count in the opening month", () => {
  const game = play(startGame(berlin), berlin, "canteen");
  expect(game.support[berlin]).toBe(8);
  expect(play(game, berlin, "canteen")).toBe(game);
  expect(play(game, berlin, "festival").support[berlin]).toBe(29);
});

test("a limited campaign can lose, even with 100 percent locally", () => {
  let game = startGame(0);
  for (let month = 0; month < rules.months; month++) {
    game = play(game, 0, month < 6 ? "festival" : "tour");
  }
  expect(game.support[0]).toBe(100);
  expect(result(game)).toBe("lost");
  expect(play(game, 1, "festival")).toBe(game);
});

test("every starting city has a winning strategy", () => {
  for (const [id, city] of cities.entries()) {
    let game = startGame(id);
    for (let i = 0; i < rules.months && result(game) === "playing"; i++) {
      const options = cities.flatMap((_, j) =>
        actions.map((action) => play(game, j, action)),
      );
      game = options.sort((a, b) => globalShare(b) - globalShare(a))[0];
    }
    expect(result(game), city.name).toBe("won");
    expect(Math.max(...game.support)).toBeLessThanOrEqual(100);
    expect(play(game, id, "tour")).toBe(game);
  }
});
