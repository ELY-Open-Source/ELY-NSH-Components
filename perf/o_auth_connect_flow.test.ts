import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1127 OAuthConnectFlow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1127" } });
  await measure(app, "1127 OAuthConnectFlow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1127 OAUTHCONNECTFLOW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
