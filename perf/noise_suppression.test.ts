import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1936 NoiseSuppression: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1936" } });
  await measure(app, "1936 NoiseSuppression mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1936 NOISESUPPRESSION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
