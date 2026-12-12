import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0724 ReceivingDock: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0724" } });
  await measure(app, "0724 ReceivingDock theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
