import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2340 SocSohGauge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2340" } });
  await measure(app, "2340 SocSohGauge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2340 SOCSOHGAUGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
