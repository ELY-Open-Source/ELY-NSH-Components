import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2567 McpServerList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2567" } });
  await measure(app, "2567 McpServerList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2567 MCPSERVERLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
