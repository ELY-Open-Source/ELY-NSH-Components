import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1890 AvatarEditor: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1890" } });
  await measure(app, "1890 AvatarEditor theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
