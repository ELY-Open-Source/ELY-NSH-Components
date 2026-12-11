import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0608 StoreSearchBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0608" } });
  await measure(app, "0608 StoreSearchBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0608 STORESEARCHBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
