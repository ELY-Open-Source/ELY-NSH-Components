import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0778 ColdChainMonitor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0778" } });
  await measure(app, "0778 ColdChainMonitor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0778 COLDCHAINMONITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
