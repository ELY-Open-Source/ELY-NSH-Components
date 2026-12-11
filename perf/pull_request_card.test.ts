import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1166 PullRequestCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1166" } });
  await measure(app, "1166 PullRequestCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1166 PULLREQUESTCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
