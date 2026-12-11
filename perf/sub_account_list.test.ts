import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0492 SubAccountList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0492" } });
  await measure(app, "0492 SubAccountList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0492 SUBACCOUNTLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
