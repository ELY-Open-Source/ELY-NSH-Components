import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0449 ComplianceAttestation: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0449" } });
  await measure(app, "0449 ComplianceAttestation mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0449 COMPLIANCEATTESTATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
