import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1746 PromoApply: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1746" } });
  await measure(app, "1746 PromoApply mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1746 PROMOAPPLY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
