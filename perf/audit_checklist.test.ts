import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2256 AuditChecklist: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2256" } });
  await measure(app, "2256 AuditChecklist mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2256 AUDITCHECKLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
