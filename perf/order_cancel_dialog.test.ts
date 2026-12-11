import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0661 OrderCancelDialog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0661" } });
  await measure(app, "0661 OrderCancelDialog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0661 ORDERCANCELDIALOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
