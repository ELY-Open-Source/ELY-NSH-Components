import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1281 SignatureTrack: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1281" } });
  await measure(app, "1281 SignatureTrack mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1281 SIGNATURETRACK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
