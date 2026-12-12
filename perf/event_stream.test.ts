import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2436 EventStream: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2436" } });
  await measure(app, "2436 EventStream theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
