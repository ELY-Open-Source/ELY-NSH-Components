import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0443 ConcentrationWarning: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0443" } });
  await measure(app, "0443 ConcentrationWarning mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0443 CONCENTRATIONWARNING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
