import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0509 TransferStatusTracker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0509" } });
  await measure(app, "0509 TransferStatusTracker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0509 TRANSFERSTATUSTRACKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
