import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2055 AssignmentDesk: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2055" } });
  await measure(app, "2055 AssignmentDesk mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2055 ASSIGNMENTDESK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
