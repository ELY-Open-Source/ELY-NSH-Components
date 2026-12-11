import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0128 LoginForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0128" } });
  await measure(app, "0128 LoginForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0128 LOGINFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
