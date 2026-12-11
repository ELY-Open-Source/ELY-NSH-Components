import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0865 NursingTaskList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0865" } });
  await measure(app, "0865 NursingTaskList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0865 NURSINGTASKLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
