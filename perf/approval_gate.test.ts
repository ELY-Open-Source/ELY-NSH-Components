import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1189 ApprovalGate: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1189" } });
  await measure(app, "1189 ApprovalGate mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1189 APPROVALGATE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
