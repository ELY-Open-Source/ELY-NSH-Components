import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1098 ImpersonateBanner: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1098" } });
  await measure(app, "1098 ImpersonateBanner mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1098 IMPERSONATEBANNER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
