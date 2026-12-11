import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2548 ToolResultView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2548" } });
  await measure(app, "2548 ToolResultView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2548 TOOLRESULTVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
