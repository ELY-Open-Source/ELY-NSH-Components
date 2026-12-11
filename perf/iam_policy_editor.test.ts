import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1249 IamPolicyEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1249" } });
  await measure(app, "1249 IamPolicyEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1249 IAMPOLICYEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
