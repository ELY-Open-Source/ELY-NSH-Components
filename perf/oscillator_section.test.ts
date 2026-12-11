import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1312 OscillatorSection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1312" } });
  await measure(app, "1312 OscillatorSection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1312 OSCILLATORSECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
