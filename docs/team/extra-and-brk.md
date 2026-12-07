# Extra, and selling another shop's item

## Short answer

- **Extra (Ziada)** raises the price of one cart line. Every cashier has it, next to **Discount (Punguzo)**.
- **Sell another shop's item (Uza bidhaa ya duka lingine)** is for something the shop does not have, fetched from another shop and sold to the customer. The owner turns it on in **Settings → Features (Vipengele)**.
- **Reports → Other shops and Extra (Maduka mengine na Ziada)** lists both. Use it for the evening count and to pay the other shops.

Before v2.0.27 this was called **Brk** in English and **winga** in Kiswahili. People did not understand those words, so the screens now say what it is.

## Raise a price with Extra

1. Add the product to the cart.
2. Press **Extra (Ziada)** on that line.
3. Choose **TZS** and type the amount to add to **each** item, or choose **Percent (Asilimia)**.
4. Press **Apply (Weka)**. The line and the total go up.

To take it off, press the badge again and press **Remove (Ondoa)**.

## Sell another shop's item

1. The owner turns on **Settings → Features (Vipengele) → Sell other shops' items (Uza bidhaa za maduka mengine)** and saves.
2. At the till, press **Sell another shop's item (Uza bidhaa ya duka lingine)** under the cart.
3. Type what was sold, how many, and **Customer pays (Mteja analipa)** for each one.
4. Type **You pay the other shop (Unalipa duka lingine)**: the total for the line, not for each one. It must be filled in. Type 0 if you pay nothing.
5. Check **Your profit (Faida yako)** on the same window, then add it to the cart and take payment as usual.

**Example:** the customer pays 25,000 and you pay the other shop 20,000. Your profit is 5,000. If the shop charges VAT, the VAT in the 25,000 (3,814) comes off too, so the profit is 1,186.

The same button is on **New order** for customer orders and in the invoice editor.

## How it shows in reports

- **Takings (Makusanyo)** are the shop's own goods only. The 25,000 is not in them.
- **Gross profit (Faida ghafi)** is the profit on the shop's own goods plus the 5,000 kept.
- **Sales per day** and **Products sold** show the same takings and the same profit at the top for the same dates.
- **How customers paid** still counts the full 25,000, because that money came in.

## Common questions

- **Does the customer see that it came from another shop?** No. The receipt and the invoice show only the item name and the price.
- **Does it change stock?** No. It is not one of the shop's products.
- **An old sale shows the full price as profit.** Before v2.0.27 the amount for the other shop could be left empty, and empty was saved as 0. The app cannot know what was really paid. Void that sale and record it again with the right amount; use [the day picker](past-day-sales.md) to keep it on its own day.
- **Who gets the Extra?** The report shows which staff member made each sale. It does not record a fundi's name.
- **Can I refund another shop's item?** Not on its own yet. Void the sale and sell again.
- **The button is missing.** The owner has not turned the switch on, or the till page needs a refresh after saving.
- **Why is Discount missing but Extra is there?** Discount needs the till discount permission on the person's role. Extra does not.
- **Does Discount come off each item?** Yes, the same as Extra. 500 off a line of 3 takes 1,500 off.
