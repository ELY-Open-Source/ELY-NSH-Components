import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1241 ContainerLogs: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1241" } });
  await measure(app, "1241 ContainerLogs mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1241 CONTAINERLOGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
