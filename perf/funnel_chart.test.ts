import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0227 FunnelChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0227" } });
  await measure(app, "0227 FunnelChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0227 FUNNELCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
