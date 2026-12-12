import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1241 ContainerLogs: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1241" } });
  await measure(app, "1241 ContainerLogs theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
