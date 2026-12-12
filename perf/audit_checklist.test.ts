import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2256 AuditChecklist: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2256" } });
  await measure(app, "2256 AuditChecklist theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
