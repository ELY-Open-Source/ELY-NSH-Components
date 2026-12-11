import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2384 DemandChargeAlert: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2384" } });
  await measure(app, "2384 DemandChargeAlert mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2384 DEMANDCHARGEALERT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
