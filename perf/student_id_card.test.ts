import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1022 StudentIdCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1022" } });
  await measure(app, "1022 StudentIdCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1022 STUDENTIDCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
