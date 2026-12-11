import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0386 OpenOrdersTable: sorts and scrolls", async () => {
  const app = await open("../App.tsx", { storage: { page: "0386" } });
  await app.press("0386 OPENORDERSTABLE");
  await app.waitFor("role:list[OPEN ORDERS]");
  await measure(app, "0386 OpenOrdersTable sort and scroll", async () => {
    for (const column of ["PRICE", "QTY", "PRICE", "QTY"]) {
      await app.press(`${column} >> nth=0`);
      await app.scroll("role:list[OPEN ORDERS]", 600);
      await app.scroll("role:list[OPEN ORDERS]", -600);
    }
  });
}, 60_000);
