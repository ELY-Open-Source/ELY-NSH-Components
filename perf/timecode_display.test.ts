import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1402 TimecodeDisplay: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1402" } });
  await measure(app, "1402 TimecodeDisplay theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
