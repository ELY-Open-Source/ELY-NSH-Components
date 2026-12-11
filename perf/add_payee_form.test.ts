import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0511 AddPayeeForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0511" } });
  await measure(app, "0511 AddPayeeForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0511 ADDPAYEEFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
