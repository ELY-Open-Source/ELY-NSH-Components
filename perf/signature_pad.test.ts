import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0138 SignaturePad: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0138" } });
  await measure(app, "0138 SignaturePad mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0138 SIGNATUREPAD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
