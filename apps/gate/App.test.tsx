import { expect, open, test } from "nsh/test";

test("opens the gate", async () => {
  const app = await open("./App.tsx");
  expect(app.shows("id:gate")).toBe(true);
});
