import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0138 SignaturePad: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0138" } });
  await measure(app, "0138 SignaturePad theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
