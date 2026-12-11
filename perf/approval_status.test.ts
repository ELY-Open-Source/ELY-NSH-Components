import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1469 ApprovalStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1469" } });
  await measure(app, "1469 ApprovalStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1469 APPROVALSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
