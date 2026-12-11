import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1095 AuditLogTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1095" } });
  await measure(app, "1095 AuditLogTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1095 AUDITLOGTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
