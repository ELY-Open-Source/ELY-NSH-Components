import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0651 ReturnRequestWizard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0651" } });
  await measure(app, "0651 ReturnRequestWizard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0651 RETURNREQUESTWIZARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
