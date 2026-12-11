import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0494 TransferForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0494" } });
  await measure(app, "0494 TransferForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0494 TRANSFERFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
