import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0322 LedBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0322" } });
  await measure(app, "0322 LedBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0322 LEDBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
