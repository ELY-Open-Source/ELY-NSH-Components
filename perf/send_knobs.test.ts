import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1295 SendKnobs: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1295" } });
  await measure(app, "1295 SendKnobs mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1295 SENDKNOBS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
