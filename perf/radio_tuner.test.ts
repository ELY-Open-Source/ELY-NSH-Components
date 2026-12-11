import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1654 RadioTuner: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1654" } });
  await measure(app, "1654 RadioTuner mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1654 RADIOTUNER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
