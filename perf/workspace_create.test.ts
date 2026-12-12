import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1054 WorkspaceCreate: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1054" } });
  await measure(app, "1054 WorkspaceCreate theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
