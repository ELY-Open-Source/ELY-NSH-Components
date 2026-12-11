import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0575 AccountTypeChooser: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0575" } });
  await measure(app, "0575 AccountTypeChooser mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0575 ACCOUNTTYPECHOOSER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
