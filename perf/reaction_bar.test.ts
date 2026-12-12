import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0275 ReactionBar: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0275" } });
  await measure(app, "0275 ReactionBar theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
