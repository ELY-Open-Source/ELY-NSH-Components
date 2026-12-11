import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0724 ReceivingDock: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0724" } });
  await measure(app, "0724 ReceivingDock mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0724 RECEIVINGDOCK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
