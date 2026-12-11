import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0377 CryptoTicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0377" } });
  await measure(app, "0377 CryptoTicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0377 CRYPTOTICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
