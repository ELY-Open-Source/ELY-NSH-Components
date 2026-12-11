import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1173 IssueDetail: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1173" } });
  await measure(app, "1173 IssueDetail mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1173 ISSUEDETAIL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
