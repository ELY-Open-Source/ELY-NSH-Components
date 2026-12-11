import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0997 StudentProfile: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0997" } });
  await measure(app, "0997 StudentProfile mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0997 STUDENTPROFILE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
