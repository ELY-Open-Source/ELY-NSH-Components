import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1402 TimecodeDisplay: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1402" } });
  await measure(app, "1402 TimecodeDisplay mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1402 TIMECODEDISPLAY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
