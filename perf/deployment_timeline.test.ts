import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1187 DeploymentTimeline: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1187" } });
  await measure(app, "1187 DeploymentTimeline mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1187 DEPLOYMENTTIMELINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
