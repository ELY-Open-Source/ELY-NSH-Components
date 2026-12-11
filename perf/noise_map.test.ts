import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2444 NoiseMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2444" } });
  await measure(app, "2444 NoiseMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2444 NOISEMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
