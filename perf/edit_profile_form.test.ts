import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1889 EditProfileForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1889" } });
  await measure(app, "1889 EditProfileForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1889 EDITPROFILEFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
