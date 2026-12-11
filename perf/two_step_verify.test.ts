import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1955 TwoStepVerify: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1955" } });
  await measure(app, "1955 TwoStepVerify mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1955 TWOSTEPVERIFY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
