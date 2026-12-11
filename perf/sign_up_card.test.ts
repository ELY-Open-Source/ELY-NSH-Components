import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1048 SignUpCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1048" } });
  await measure(app, "1048 SignUpCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1048 SIGNUPCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
