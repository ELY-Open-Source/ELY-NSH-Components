import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0346 EnvelopeEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0346" } });
  await measure(app, "0346 EnvelopeEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0346 ENVELOPEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
