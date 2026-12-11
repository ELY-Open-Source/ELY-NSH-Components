import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2044 MerchShelf: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2044" } });
  await measure(app, "2044 MerchShelf mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2044 MERCHSHELF");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
