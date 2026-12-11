import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1952 LocationSharingSettings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1952" } });
  await measure(app, "1952 LocationSharingSettings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1952 LOCATIONSHARINGSETTINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
