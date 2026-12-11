import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1472 ReviewerList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1472" } });
  await measure(app, "1472 ReviewerList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1472 REVIEWERLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
