import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0970 AssignmentSubmit: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0970" } });
  await measure(app, "0970 AssignmentSubmit mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0970 ASSIGNMENTSUBMIT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
