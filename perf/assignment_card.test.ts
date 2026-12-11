import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0969 AssignmentCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0969" } });
  await measure(app, "0969 AssignmentCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0969 ASSIGNMENTCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
