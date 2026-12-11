import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1054 WorkspaceCreate: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1054" } });
  await measure(app, "1054 WorkspaceCreate mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1054 WORKSPACECREATE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
