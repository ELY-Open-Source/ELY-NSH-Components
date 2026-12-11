import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2066 ContributorManager: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2066" } });
  await measure(app, "2066 ContributorManager mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2066 CONTRIBUTORMANAGER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
