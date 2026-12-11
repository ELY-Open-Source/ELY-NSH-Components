import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1159 RepoHeader: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1159" } });
  await measure(app, "1159 RepoHeader mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1159 REPOHEADER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
