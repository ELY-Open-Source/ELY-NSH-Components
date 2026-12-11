import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2614 VersionDeploy: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2614" } });
  await measure(app, "2614 VersionDeploy mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2614 VERSIONDEPLOY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
