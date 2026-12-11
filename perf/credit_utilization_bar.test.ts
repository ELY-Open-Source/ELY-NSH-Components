import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0527 CreditUtilizationBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0527" } });
  await measure(app, "0527 CreditUtilizationBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0527 CREDITUTILIZATIONBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
