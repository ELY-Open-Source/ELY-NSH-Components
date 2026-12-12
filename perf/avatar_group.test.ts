import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0089 AvatarGroup: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0089" } });
  await measure(app, "0089 AvatarGroup theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
