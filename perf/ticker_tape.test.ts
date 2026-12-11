import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0363 TickerTape: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0363" } });
  await measure(app, "0363 TickerTape mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0363 TICKERTAPE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
