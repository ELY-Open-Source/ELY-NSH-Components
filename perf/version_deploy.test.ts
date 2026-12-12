import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2614 VersionDeploy: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2614" } });
  await measure(app, "2614 VersionDeploy theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
