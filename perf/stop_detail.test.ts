import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1751 StopDetail: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1751" } });
  await measure(app, "1751 StopDetail mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1751 STOPDETAIL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
