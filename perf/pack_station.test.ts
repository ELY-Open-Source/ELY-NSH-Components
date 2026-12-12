import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0730 PackStation: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0730" } });
  await measure(app, "0730 PackStation theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
