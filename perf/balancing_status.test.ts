import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2355 BalancingStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2355" } });
  await measure(app, "2355 BalancingStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2355 BALANCINGSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
