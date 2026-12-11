import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0783 SignatureCapture: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0783" } });
  await measure(app, "0783 SignatureCapture mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0783 SIGNATURECAPTURE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
