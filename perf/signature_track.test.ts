import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1281 SignatureTrack: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1281" } });
  await measure(app, "1281 SignatureTrack theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
