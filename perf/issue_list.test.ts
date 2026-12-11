import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1172 IssueList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1172" } });
  await measure(app, "1172 IssueList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1172 ISSUELIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
