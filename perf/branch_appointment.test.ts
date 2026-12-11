import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0587 BranchAppointment: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0587" } });
  await measure(app, "0587 BranchAppointment mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0587 BRANCHAPPOINTMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
