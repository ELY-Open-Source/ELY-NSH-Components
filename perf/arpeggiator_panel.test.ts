import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0335 ArpeggiatorPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0335" } });
  await measure(app, "0335 ArpeggiatorPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0335 ARPEGGIATORPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
