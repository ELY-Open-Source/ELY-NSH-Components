import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0582 SuspiciousTxnConfirm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0582" } });
  await measure(app, "0582 SuspiciousTxnConfirm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0582 SUSPICIOUSTXNCONFIRM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
