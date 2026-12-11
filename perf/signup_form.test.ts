import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0129 SignupForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0129" } });
  await measure(app, "0129 SignupForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0129 SIGNUPFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
