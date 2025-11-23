Here are a few example URLs you can use with `curl`, your browser, or tools like Postman/Insomnia to test the API endpoints running at `http://localhost:3133`.

**1. Health Check:**

*   Purpose: Simple check if the server is running.
*   URL: `http://localhost:3133/health`
*   Method: `GET`
*   Expected Result: Plain text `OK` with a 200 status code.

**2. Basic Feed (Default Page 1, Limit 10):**

*   Purpose: Get the latest items with default pagination.
*   URL: `http://localhost:3133/feed`
*   Method: `GET`
*   Expected Result: JSON `PaginatedResponse<FeedItemResponse>` containing the first 10 items (or fewer if less than 10 exist), ordered by date descending. Check `total`, `page`, `totalPages`.

**3. Feed - Specific Page and Limit:**

*   Purpose: Test pagination controls.
*   URL: `http://localhost:3133/feed?page=2&limit=5`
*   Method: `GET`
*   Expected Result: JSON `PaginatedResponse` showing page 2, containing items 6-10 (assuming limit 5), with updated `total`, `page`, `totalPages`.

**4. Feed - Filter by Transaction Type:**

*   Purpose: Test filtering by `socialShoppingTransactionTypeId`. (Use a valid ID like `3` or `5` from your data).
*   URL: `http://localhost:3133/feed?transaction_type=3`
*   Method: `GET`
*   Expected Result: JSON `PaginatedResponse` containing only items with `socialShoppingTransactionTypeId` equal to 3.

**5. Feed - Filter by Brand Name:**

*   Purpose: Test filtering by canonical brand name. **Use a name obtained from the `/brands` endpoint.**
*   URL: `http://localhost:3133/feed?brand_name=Samsung` (Replace `Samsung` with a real brand name from your DB, URL-encode if necessary e.g., `L'Oréal%20Paris`).
*   Method: `GET`
*   Expected Result: JSON `PaginatedResponse` containing only items matching that brand.

**6. Feed - Filter by City Name:**

*   Purpose: Test filtering by canonical city name. **Use a name obtained from the `/cities` endpoint.**
*   URL: `http://localhost:3133/feed?city_name=Zürich` (Replace `Zürich` with a real canonical city name from your DB, URL-encode if necessary).
*   Method: `GET`
*   Expected Result: JSON `PaginatedResponse` containing only items matching that canonical city (where `mappingStatus` is likely 'mapped').

**7. Feed - Filter by Date Range:**

*   Purpose: Test date filtering. Use ISO 8601 format (URL encoded).
*   URL: `http://localhost:3133/feed?start_date=2025-04-10T00:00:00Z&end_date=2025-04-10T23:59:59Z` (Adjust dates to match your data range. `%3A` might be needed for `:` depending on client).
*   Method: `GET`
*   Expected Result: JSON `PaginatedResponse` containing only items within that specific date range.

**8. Feed - Filter by Search Term:**

*   Purpose: Test the general search across multiple fields.
*   URL: `http://localhost:3133/feed?search=Nutrition` (Replace `Nutrition` with a relevant term).
*   Method: `GET`
*   Expected Result: JSON `PaginatedResponse` containing items where "Nutrition" appears in product name, brand, search string, etc.

**9. Feed - Combined Filters:**

*   Purpose: Test combining multiple filters.
*   URL: `http://localhost:3133/feed?brand_name=LEGO&search=Police&limit=20`
*   Method: `GET`
*   Expected Result: JSON `PaginatedResponse` for items matching the brand "LEGO" and containing "Police" in searchable fields, with up to 20 items per page.

**10. Get Brands (Default):**

*   Purpose: Get the first page of unique canonical brand names.
*   URL: `http://localhost:3133/brands`
*   Method: `GET`
*   Expected Result: JSON `PaginatedResponse<String>` containing brand names.

**11. Get Brands (Paginated + Search):**

*   Purpose: Test pagination and search for brands.
*   URL: `http://localhost:3133/brands?page=1&limit=10&search=Sam`
*   Method: `GET`
*   Expected Result: JSON `PaginatedResponse<String>` containing brand names starting with "Sam" (case-insensitive), limited to 10 per page.

**12. Get Cities (Default):**

*   Purpose: Get the first page of unique canonical *Swiss* city names.
*   URL: `http://localhost:3133/cities`
*   Method: `GET`
*   Expected Result: JSON `PaginatedResponse<String>` containing Swiss city names.

**13. Get Cities (Paginated + Search):**

*   Purpose: Test pagination and search for cities.
*   URL: `http://localhost:3133/cities?limit=15&search=gen`
*   Method: `GET`
*   Expected Result: JSON `PaginatedResponse<String>` containing Swiss city names containing "gen" (case-insensitive), limited to 15 per page.

**Testing Tips:**

*   **Inspect Headers:** Check the `Content-Type` header is `application/json`.
*   **Check Status Codes:** Ensure you get `200 OK` for successful requests. Test invalid requests (e.g., bad date format, non-numeric limit) to see if you get appropriate error codes (like `400 Bad Request` - although your current handlers mostly return `500 Internal Server Error`).
*   **Vary Combinations:** Test different combinations of filters.
*   **Edge Cases:** Test with page numbers beyond the total pages, zero limits, empty search strings, names/terms that don't exist.
*   **URL Encoding:** Be mindful that special characters in query parameter values (spaces, accents, `:`, `/`) might need to be URL-encoded (e.g., space becomes `%20`). Most modern clients handle this automatically, but `curl` might require manual encoding or putting the URL in quotes.
