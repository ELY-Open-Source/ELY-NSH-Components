import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2629 AuditTrailAi: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2629" } });
  await measure(app, "2629 AuditTrailAi mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2629 AUDITTRAILAI");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
