# \PdfAPI

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**BookmarksRead**](PdfAPI.md#BookmarksRead) | **Post** /v1/pdf/bookmarks/read | Read bookmarks
[**BookmarksWrite**](PdfAPI.md#BookmarksWrite) | **Post** /v1/pdf/bookmarks/write | Write bookmarks
[**ConvertPdf**](PdfAPI.md#ConvertPdf) | **Post** /v1/pdf/convert | Convert PDFs to PDF/A or PDF/UA
[**Embed**](PdfAPI.md#Embed) | **Post** /v1/pdf/embed | Attach files
[**Encrypt**](PdfAPI.md#Encrypt) | **Post** /v1/pdf/encrypt | Encrypt a PDF
[**Facturx**](PdfAPI.md#Facturx) | **Post** /v1/pdf/factur-x | Embed Factur-X XML
[**Flatten**](PdfAPI.md#Flatten) | **Post** /v1/pdf/flatten | Flatten a PDF
[**Merge**](PdfAPI.md#Merge) | **Post** /v1/pdf/merge | Merge PDFs
[**MetadataRead**](PdfAPI.md#MetadataRead) | **Post** /v1/pdf/metadata/read | Read metadata
[**MetadataWrite**](PdfAPI.md#MetadataWrite) | **Post** /v1/pdf/metadata/write | Write metadata
[**Optimize**](PdfAPI.md#Optimize) | **Post** /v1/pdf/optimize | Optimise a PDF
[**Rotate**](PdfAPI.md#Rotate) | **Post** /v1/pdf/rotate | Rotate pages
[**Sign**](PdfAPI.md#Sign) | **Post** /v1/pdf/sign | Sign a PDF
[**Split**](PdfAPI.md#Split) | **Post** /v1/pdf/split | Split a PDF
[**Stamp**](PdfAPI.md#Stamp) | **Post** /v1/pdf/stamp | Add a stamp
[**Watermark**](PdfAPI.md#Watermark) | **Post** /v1/pdf/watermark | Add a watermark



## BookmarksRead

> map[string]interface{} BookmarksRead(ctx).Files(files).OutputFilename(outputFilename).Execute()

Read bookmarks



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := []*os.File{"TODO"} // []*os.File | The PDF to work on. Several for merge.
	outputFilename := "outputFilename_example" // string |  (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfAPI.BookmarksRead(context.Background()).Files(files).OutputFilename(outputFilename).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfAPI.BookmarksRead``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `BookmarksRead`: map[string]interface{}
	fmt.Fprintf(os.Stdout, "Response from `PdfAPI.BookmarksRead`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiBookmarksReadRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | **[]*os.File** | The PDF to work on. Several for merge. | 
 **outputFilename** | **string** |  | 

### Return type

**map[string]interface{}**

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## BookmarksWrite

> *os.File BookmarksWrite(ctx).Bookmarks(bookmarks).Files(files).OutputFilename(outputFilename).Execute()

Write bookmarks



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	bookmarks := "bookmarks_example" // string | JSON array of `{title, page, children}`, sent as text.
	files := os.NewFile(1234, "some_file") // *os.File | 
	outputFilename := "outputFilename_example" // string |  (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfAPI.BookmarksWrite(context.Background()).Bookmarks(bookmarks).Files(files).OutputFilename(outputFilename).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfAPI.BookmarksWrite``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `BookmarksWrite`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `PdfAPI.BookmarksWrite`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiBookmarksWriteRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **bookmarks** | **string** | JSON array of &#x60;{title, page, children}&#x60;, sent as text. | 
 **files** | ***os.File** |  | 
 **outputFilename** | **string** |  | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/pdf, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## ConvertPdf

> *os.File ConvertPdf(ctx).Files(files).AssetLibrary(assetLibrary).AssetLibraryHash(assetLibraryHash).Assets(assets).FitToWidth(fitToWidth).FontLibrary(fontLibrary).FontLibraryHash(fontLibraryHash).HtmlEngine(htmlEngine).Landscape(landscape).Margin(margin).Merge(merge).NativePageRanges(nativePageRanges).OutputFilename(outputFilename).PaperSize(paperSize).Password(password).Pdfa(pdfa).Pdfua(pdfua).To(to).Execute()

Convert PDFs to PDF/A or PDF/UA



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := []*os.File{"TODO"} // []*os.File | One or more documents.
	assetLibrary := os.NewFile(1234, "some_file") // *os.File | A ZIP of images and stylesheets for this request's HTML pages to name, as an upload to `/v1/assets`. A name in it wins over a mounted or a stored one. (optional)
	assetLibraryHash := "assetLibraryHash_example" // string | The hex SHA-256 of an `assetLibrary` this caller sent recently, in place of the file. (optional)
	assets := []*os.File{"TODO"} // []*os.File | Images (PNG, JPEG, GIF, SVG, WebP), stylesheets and fonts an HTML page names by file name, as in `<img src=\\\"logo.png\\\">`. Every stylesheet applies to the whole page. Nothing is fetched from anywhere else. (optional)
	fitToWidth := true // bool | Scale each spreadsheet so its columns fit the page width, on as many pages down as it needs. Cannot be sent with `singlePageSheets`. (optional)
	fontLibrary := os.NewFile(1234, "some_file") // *os.File | A ZIP of TTF, OTF and TTC fonts for this request alone, at most 200 of them, as an upload to `/v1/fonts`. Cannot be sent with `fonts`. (optional)
	fontLibraryHash := "fontLibraryHash_example" // string | The hex SHA-256 of a `fontLibrary` this caller sent recently, in place of the file. (optional)
	htmlEngine := "htmlEngine_example" // string | What turns HTML into PDF: `fagus` (default), a layout engine with no browser and no network, or `libreoffice`. (optional)
	landscape := true // bool | Turn every page to landscape. With `paperSize`, the paper is turned. In HTML, an `@page { size }` rule wins unless `paperSize` is sent. (optional)
	margin := "margin_example" // string | The margins of every page, over the document's own: one to four lengths in the order of the CSS `margin` shorthand. Presentations keep theirs. (optional)
	merge := true // bool | Merge several inputs into one PDF instead of returning a ZIP. (optional)
	nativePageRanges := "nativePageRanges_example" // string |  (optional)
	outputFilename := "outputFilename_example" // string |  (optional)
	paperSize := "paperSize_example" // string | The size of every page, over the document's own page setup or `@page` rules: `A3`, `A4`, `A5`, `B4`, `B5`, `JIS-B4`, `JIS-B5`, `Letter`, `Legal`, `Ledger` or `Tabloid`, or a width and height in `mm`, `cm`, `in`, `pt` or `px`. Presentations keep their slide size. (optional)
	password := "password_example" // string | Opens a protected input. (optional)
	pdfa := "pdfa_example" // string | PDF/A level: `PDF/A-1b`, `PDF/A-2b`, `PDF/A-2u`, `PDF/A-3b`, `PDF/A-3u`, `PDF/A-4`. (optional)
	pdfua := "pdfua_example" // string | Export as PDF/UA: `true` or `PDF/UA-1`, or `PDF/UA-2`, which is PDF 2.0 and goes with `PDF/A-4` only. (optional)
	to := "to_example" // string | Output format: `pdf`, `docx`, `xlsx`, `pptx`, `odt`, `ods`, `odp`, `html` (images inside), `txt` or `eml` (an email ready to send). Default `pdf`. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfAPI.ConvertPdf(context.Background()).Files(files).AssetLibrary(assetLibrary).AssetLibraryHash(assetLibraryHash).Assets(assets).FitToWidth(fitToWidth).FontLibrary(fontLibrary).FontLibraryHash(fontLibraryHash).HtmlEngine(htmlEngine).Landscape(landscape).Margin(margin).Merge(merge).NativePageRanges(nativePageRanges).OutputFilename(outputFilename).PaperSize(paperSize).Password(password).Pdfa(pdfa).Pdfua(pdfua).To(to).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfAPI.ConvertPdf``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `ConvertPdf`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `PdfAPI.ConvertPdf`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiConvertPdfRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | **[]*os.File** | One or more documents. | 
 **assetLibrary** | ***os.File** | A ZIP of images and stylesheets for this request&#39;s HTML pages to name, as an upload to &#x60;/v1/assets&#x60;. A name in it wins over a mounted or a stored one. | 
 **assetLibraryHash** | **string** | The hex SHA-256 of an &#x60;assetLibrary&#x60; this caller sent recently, in place of the file. | 
 **assets** | **[]*os.File** | Images (PNG, JPEG, GIF, SVG, WebP), stylesheets and fonts an HTML page names by file name, as in &#x60;&lt;img src&#x3D;\\\&quot;logo.png\\\&quot;&gt;&#x60;. Every stylesheet applies to the whole page. Nothing is fetched from anywhere else. | 
 **fitToWidth** | **bool** | Scale each spreadsheet so its columns fit the page width, on as many pages down as it needs. Cannot be sent with &#x60;singlePageSheets&#x60;. | 
 **fontLibrary** | ***os.File** | A ZIP of TTF, OTF and TTC fonts for this request alone, at most 200 of them, as an upload to &#x60;/v1/fonts&#x60;. Cannot be sent with &#x60;fonts&#x60;. | 
 **fontLibraryHash** | **string** | The hex SHA-256 of a &#x60;fontLibrary&#x60; this caller sent recently, in place of the file. | 
 **htmlEngine** | **string** | What turns HTML into PDF: &#x60;fagus&#x60; (default), a layout engine with no browser and no network, or &#x60;libreoffice&#x60;. | 
 **landscape** | **bool** | Turn every page to landscape. With &#x60;paperSize&#x60;, the paper is turned. In HTML, an &#x60;@page { size }&#x60; rule wins unless &#x60;paperSize&#x60; is sent. | 
 **margin** | **string** | The margins of every page, over the document&#39;s own: one to four lengths in the order of the CSS &#x60;margin&#x60; shorthand. Presentations keep theirs. | 
 **merge** | **bool** | Merge several inputs into one PDF instead of returning a ZIP. | 
 **nativePageRanges** | **string** |  | 
 **outputFilename** | **string** |  | 
 **paperSize** | **string** | The size of every page, over the document&#39;s own page setup or &#x60;@page&#x60; rules: &#x60;A3&#x60;, &#x60;A4&#x60;, &#x60;A5&#x60;, &#x60;B4&#x60;, &#x60;B5&#x60;, &#x60;JIS-B4&#x60;, &#x60;JIS-B5&#x60;, &#x60;Letter&#x60;, &#x60;Legal&#x60;, &#x60;Ledger&#x60; or &#x60;Tabloid&#x60;, or a width and height in &#x60;mm&#x60;, &#x60;cm&#x60;, &#x60;in&#x60;, &#x60;pt&#x60; or &#x60;px&#x60;. Presentations keep their slide size. | 
 **password** | **string** | Opens a protected input. | 
 **pdfa** | **string** | PDF/A level: &#x60;PDF/A-1b&#x60;, &#x60;PDF/A-2b&#x60;, &#x60;PDF/A-2u&#x60;, &#x60;PDF/A-3b&#x60;, &#x60;PDF/A-3u&#x60;, &#x60;PDF/A-4&#x60;. | 
 **pdfua** | **string** | Export as PDF/UA: &#x60;true&#x60; or &#x60;PDF/UA-1&#x60;, or &#x60;PDF/UA-2&#x60;, which is PDF 2.0 and goes with &#x60;PDF/A-4&#x60; only. | 
 **to** | **string** | Output format: &#x60;pdf&#x60;, &#x60;docx&#x60;, &#x60;xlsx&#x60;, &#x60;pptx&#x60;, &#x60;odt&#x60;, &#x60;ods&#x60;, &#x60;odp&#x60;, &#x60;html&#x60; (images inside), &#x60;txt&#x60; or &#x60;eml&#x60; (an email ready to send). Default &#x60;pdf&#x60;. | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/octet-stream, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## Embed

> *os.File Embed(ctx).Files(files).OutputFilename(outputFilename).Execute()

Attach files



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := []*os.File{"TODO"} // []*os.File | The PDF first, then the files to attach.
	outputFilename := "outputFilename_example" // string |  (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfAPI.Embed(context.Background()).Files(files).OutputFilename(outputFilename).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfAPI.Embed``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Embed`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `PdfAPI.Embed`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiEmbedRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | **[]*os.File** | The PDF first, then the files to attach. | 
 **outputFilename** | **string** |  | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/pdf, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## Encrypt

> *os.File Encrypt(ctx).Files(files).OwnerPassword(ownerPassword).OutputFilename(outputFilename).UserPassword(userPassword).Execute()

Encrypt a PDF



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := os.NewFile(1234, "some_file") // *os.File | One PDF.
	ownerPassword := "ownerPassword_example" // string | 
	outputFilename := "outputFilename_example" // string |  (optional)
	userPassword := "userPassword_example" // string |  (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfAPI.Encrypt(context.Background()).Files(files).OwnerPassword(ownerPassword).OutputFilename(outputFilename).UserPassword(userPassword).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfAPI.Encrypt``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Encrypt`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `PdfAPI.Encrypt`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiEncryptRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | ***os.File** | One PDF. | 
 **ownerPassword** | **string** |  | 
 **outputFilename** | **string** |  | 
 **userPassword** | **string** |  | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/pdf, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## Facturx

> *os.File Facturx(ctx).Files(files).Profile(profile).OutputFilename(outputFilename).ValidateXml(validateXml).Execute()

Embed Factur-X XML



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := []*os.File{"TODO"} // []*os.File | The PDF/A-3 invoice and the invoice XML, in CII syntax, in either order. A PDF that isn't PDF/A-3 is refused.
	profile := "profile_example" // string | `MINIMUM`, `BASIC_WL`, `BASIC`, `EN16931` (default), `EXTENDED` or `XRECHNUNG`.
	outputFilename := "outputFilename_example" // string |  (optional)
	validateXml := true // bool | `true` checks the XML with the service's EN 16931 validator first. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfAPI.Facturx(context.Background()).Files(files).Profile(profile).OutputFilename(outputFilename).ValidateXml(validateXml).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfAPI.Facturx``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Facturx`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `PdfAPI.Facturx`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiFacturxRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | **[]*os.File** | The PDF/A-3 invoice and the invoice XML, in CII syntax, in either order. A PDF that isn&#39;t PDF/A-3 is refused. | 
 **profile** | **string** | &#x60;MINIMUM&#x60;, &#x60;BASIC_WL&#x60;, &#x60;BASIC&#x60;, &#x60;EN16931&#x60; (default), &#x60;EXTENDED&#x60; or &#x60;XRECHNUNG&#x60;. | 
 **outputFilename** | **string** |  | 
 **validateXml** | **bool** | &#x60;true&#x60; checks the XML with the service&#39;s EN 16931 validator first. | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/pdf, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## Flatten

> *os.File Flatten(ctx).Files(files).OutputFilename(outputFilename).Execute()

Flatten a PDF



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := []*os.File{"TODO"} // []*os.File | The PDF to work on. Several for merge.
	outputFilename := "outputFilename_example" // string |  (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfAPI.Flatten(context.Background()).Files(files).OutputFilename(outputFilename).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfAPI.Flatten``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Flatten`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `PdfAPI.Flatten`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiFlattenRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | **[]*os.File** | The PDF to work on. Several for merge. | 
 **outputFilename** | **string** |  | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/pdf, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## Merge

> *os.File Merge(ctx).Files(files).OutputFilename(outputFilename).Execute()

Merge PDFs



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := []*os.File{"TODO"} // []*os.File | Two or more PDFs, merged in order.
	outputFilename := "outputFilename_example" // string |  (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfAPI.Merge(context.Background()).Files(files).OutputFilename(outputFilename).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfAPI.Merge``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Merge`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `PdfAPI.Merge`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiMergeRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | **[]*os.File** | Two or more PDFs, merged in order. | 
 **outputFilename** | **string** |  | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/pdf, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## MetadataRead

> map[string]interface{} MetadataRead(ctx).Files(files).OutputFilename(outputFilename).Execute()

Read metadata



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := []*os.File{"TODO"} // []*os.File | The PDF to work on. Several for merge.
	outputFilename := "outputFilename_example" // string |  (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfAPI.MetadataRead(context.Background()).Files(files).OutputFilename(outputFilename).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfAPI.MetadataRead``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `MetadataRead`: map[string]interface{}
	fmt.Fprintf(os.Stdout, "Response from `PdfAPI.MetadataRead`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiMetadataReadRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | **[]*os.File** | The PDF to work on. Several for merge. | 
 **outputFilename** | **string** |  | 

### Return type

**map[string]interface{}**

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## MetadataWrite

> *os.File MetadataWrite(ctx).Files(files).Metadata(metadata).OutputFilename(outputFilename).Execute()

Write metadata



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := os.NewFile(1234, "some_file") // *os.File | 
	metadata := "metadata_example" // string | JSON object of keys such as `Title`, `Author`, `Subject`, `Keywords`, sent as text.
	outputFilename := "outputFilename_example" // string |  (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfAPI.MetadataWrite(context.Background()).Files(files).Metadata(metadata).OutputFilename(outputFilename).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfAPI.MetadataWrite``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `MetadataWrite`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `PdfAPI.MetadataWrite`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiMetadataWriteRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | ***os.File** |  | 
 **metadata** | **string** | JSON object of keys such as &#x60;Title&#x60;, &#x60;Author&#x60;, &#x60;Subject&#x60;, &#x60;Keywords&#x60;, sent as text. | 
 **outputFilename** | **string** |  | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/pdf, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## Optimize

> *os.File Optimize(ctx).Files(files).OutputFilename(outputFilename).Execute()

Optimise a PDF



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := []*os.File{"TODO"} // []*os.File | The PDF to work on. Several for merge.
	outputFilename := "outputFilename_example" // string |  (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfAPI.Optimize(context.Background()).Files(files).OutputFilename(outputFilename).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfAPI.Optimize``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Optimize`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `PdfAPI.Optimize`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiOptimizeRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | **[]*os.File** | The PDF to work on. Several for merge. | 
 **outputFilename** | **string** |  | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/pdf, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## Rotate

> *os.File Rotate(ctx).Files(files).Rotation(rotation).OutputFilename(outputFilename).Pages(pages).Execute()

Rotate pages



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := os.NewFile(1234, "some_file") // *os.File | 
	rotation := "rotation_example" // string | 90, 180 or 270.
	outputFilename := "outputFilename_example" // string |  (optional)
	pages := "pages_example" // string | Page selection such as `1-3,5`; all when empty. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfAPI.Rotate(context.Background()).Files(files).Rotation(rotation).OutputFilename(outputFilename).Pages(pages).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfAPI.Rotate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Rotate`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `PdfAPI.Rotate`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiRotateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | ***os.File** |  | 
 **rotation** | **string** | 90, 180 or 270. | 
 **outputFilename** | **string** |  | 
 **pages** | **string** | Page selection such as &#x60;1-3,5&#x60;; all when empty. | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/pdf, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## Sign

> *os.File Sign(ctx).Files(files).Certify(certify).ContactInfo(contactInfo).Level(level).Location(location).OutputFilename(outputFilename).Page(page).Reason(reason).Signature(signature).SignerName(signerName).SigningKey(signingKey).Width(width).X(x).Y(y).Execute()

Sign a PDF



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := []*os.File{"TODO"} // []*os.File | The PDF first, then one PNG or JPEG per placement. With `signature=certificate`, at most one image: the visible appearance. With `signature=renew`, the PDF alone.
	certify := int32(56) // int32 | With `signature=certificate`: certify rather than approve, with this DocMDP permission: `1` no changes, `2` form filling and signing, `3` also annotations. Only the document's first signature can certify. (optional)
	contactInfo := "contactInfo_example" // string | With `signature=certificate`: how to reach the signer. (optional)
	level := "level_example" // string | With `signature=certificate`: the PAdES level, `b-b`, `b-t` (with an RFC 3161 timestamp), `b-lt` (and validation data in a DSS) or `b-lta` (and a document timestamp). Default the service's `RUSTICDOC_SIGNING_LEVEL`, `b-b` unless set. (optional)
	location := "location_example" // string | With `signature=certificate`: where it was signed. (optional)
	outputFilename := "outputFilename_example" // string |  (optional)
	page := int32(56) // int32 | 1-based page of each image; repeat the field for several. (optional)
	reason := "reason_example" // string | With `signature=certificate`: why the document was signed. (optional)
	signature := "signature_example" // string | `image` (default) draws the images and is not a cryptographic signature. `certificate` signs with the service's key (PAdES, `/ETSI.CAdES.detached`), invisibly unless an image or a position is sent. `renew` takes a file signed at `b-lta` and adds validation data for its last document timestamp and a new document timestamp, which keeps the signature verifiable after the old timestamp's certificate expires; it takes no other field than `outputFilename`. (optional)
	signerName := "signerName_example" // string | With `signature=certificate`: the signer's name as shown. Validators identify the signer by the certificate, not by this. (optional)
	signingKey := "signingKey_example" // string | With `signature=certificate`: a named key from `RUSTICDOC_SIGNING_KEYS` instead of the default one. (optional)
	width := float32(3.4) // float32 | Width in points. Default the image's natural size, or 200 for a text appearance. (optional)
	x := float32(3.4) // float32 | Points from the page's left edge to the image's left edge. (optional)
	y := float32(3.4) // float32 | Points from the page's bottom edge to the image's bottom edge. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfAPI.Sign(context.Background()).Files(files).Certify(certify).ContactInfo(contactInfo).Level(level).Location(location).OutputFilename(outputFilename).Page(page).Reason(reason).Signature(signature).SignerName(signerName).SigningKey(signingKey).Width(width).X(x).Y(y).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfAPI.Sign``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Sign`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `PdfAPI.Sign`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiSignRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | **[]*os.File** | The PDF first, then one PNG or JPEG per placement. With &#x60;signature&#x3D;certificate&#x60;, at most one image: the visible appearance. With &#x60;signature&#x3D;renew&#x60;, the PDF alone. | 
 **certify** | **int32** | With &#x60;signature&#x3D;certificate&#x60;: certify rather than approve, with this DocMDP permission: &#x60;1&#x60; no changes, &#x60;2&#x60; form filling and signing, &#x60;3&#x60; also annotations. Only the document&#39;s first signature can certify. | 
 **contactInfo** | **string** | With &#x60;signature&#x3D;certificate&#x60;: how to reach the signer. | 
 **level** | **string** | With &#x60;signature&#x3D;certificate&#x60;: the PAdES level, &#x60;b-b&#x60;, &#x60;b-t&#x60; (with an RFC 3161 timestamp), &#x60;b-lt&#x60; (and validation data in a DSS) or &#x60;b-lta&#x60; (and a document timestamp). Default the service&#39;s &#x60;RUSTICDOC_SIGNING_LEVEL&#x60;, &#x60;b-b&#x60; unless set. | 
 **location** | **string** | With &#x60;signature&#x3D;certificate&#x60;: where it was signed. | 
 **outputFilename** | **string** |  | 
 **page** | **int32** | 1-based page of each image; repeat the field for several. | 
 **reason** | **string** | With &#x60;signature&#x3D;certificate&#x60;: why the document was signed. | 
 **signature** | **string** | &#x60;image&#x60; (default) draws the images and is not a cryptographic signature. &#x60;certificate&#x60; signs with the service&#39;s key (PAdES, &#x60;/ETSI.CAdES.detached&#x60;), invisibly unless an image or a position is sent. &#x60;renew&#x60; takes a file signed at &#x60;b-lta&#x60; and adds validation data for its last document timestamp and a new document timestamp, which keeps the signature verifiable after the old timestamp&#39;s certificate expires; it takes no other field than &#x60;outputFilename&#x60;. | 
 **signerName** | **string** | With &#x60;signature&#x3D;certificate&#x60;: the signer&#39;s name as shown. Validators identify the signer by the certificate, not by this. | 
 **signingKey** | **string** | With &#x60;signature&#x3D;certificate&#x60;: a named key from &#x60;RUSTICDOC_SIGNING_KEYS&#x60; instead of the default one. | 
 **width** | **float32** | Width in points. Default the image&#39;s natural size, or 200 for a text appearance. | 
 **x** | **float32** | Points from the page&#39;s left edge to the image&#39;s left edge. | 
 **y** | **float32** | Points from the page&#39;s bottom edge to the image&#39;s bottom edge. | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/pdf, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## Split

> *os.File Split(ctx).Files(files).SplitMode(splitMode).SplitSpan(splitSpan).OutputFilename(outputFilename).SplitUnify(splitUnify).Execute()

Split a PDF



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := os.NewFile(1234, "some_file") // *os.File | 
	splitMode := "splitMode_example" // string | `pages` or `intervals`.
	splitSpan := "splitSpan_example" // string | For `pages`: ranges such as `1-3,5`. For `intervals`: pages per file.
	outputFilename := "outputFilename_example" // string |  (optional)
	splitUnify := true // bool | For `pages`: one file holding every range instead of one per range. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfAPI.Split(context.Background()).Files(files).SplitMode(splitMode).SplitSpan(splitSpan).OutputFilename(outputFilename).SplitUnify(splitUnify).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfAPI.Split``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Split`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `PdfAPI.Split`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiSplitRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | ***os.File** |  | 
 **splitMode** | **string** | &#x60;pages&#x60; or &#x60;intervals&#x60;. | 
 **splitSpan** | **string** | For &#x60;pages&#x60;: ranges such as &#x60;1-3,5&#x60;. For &#x60;intervals&#x60;: pages per file. | 
 **outputFilename** | **string** |  | 
 **splitUnify** | **bool** | For &#x60;pages&#x60;: one file holding every range instead of one per range. | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/octet-stream, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## Stamp

> *os.File Stamp(ctx).Files(files).Colour(colour).FontSize(fontSize).Opacity(opacity).OutputFilename(outputFilename).Pages(pages).Position(position).Rotation(rotation).Scale(scale).Text(text).Execute()

Add a stamp



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := []*os.File{"TODO"} // []*os.File | The PDF, and optionally an image or PDF to use as the mark.
	colour := "colour_example" // string | Hex colour such as `#ff0000`. Default `#808080`. (optional)
	fontSize := float32(3.4) // float32 | Size of a text mark in points. Default 24. (optional)
	opacity := float32(3.4) // float32 | 0 to 1. (optional)
	outputFilename := "outputFilename_example" // string |  (optional)
	pages := "pages_example" // string | Page selection such as `1-3,5`. (optional)
	position := "position_example" // string | `top-left`, `top-center`, `top-right`, `center`, `bottom-left`, `bottom-center`, `bottom-right`. (optional)
	rotation := float32(3.4) // float32 | Degrees. (optional)
	scale := float32(3.4) // float32 | Relative to the page width, 0 to 1. (optional)
	text := "text_example" // string | Text for a text mark; omit when sending an image or PDF. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfAPI.Stamp(context.Background()).Files(files).Colour(colour).FontSize(fontSize).Opacity(opacity).OutputFilename(outputFilename).Pages(pages).Position(position).Rotation(rotation).Scale(scale).Text(text).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfAPI.Stamp``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Stamp`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `PdfAPI.Stamp`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiStampRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | **[]*os.File** | The PDF, and optionally an image or PDF to use as the mark. | 
 **colour** | **string** | Hex colour such as &#x60;#ff0000&#x60;. Default &#x60;#808080&#x60;. | 
 **fontSize** | **float32** | Size of a text mark in points. Default 24. | 
 **opacity** | **float32** | 0 to 1. | 
 **outputFilename** | **string** |  | 
 **pages** | **string** | Page selection such as &#x60;1-3,5&#x60;. | 
 **position** | **string** | &#x60;top-left&#x60;, &#x60;top-center&#x60;, &#x60;top-right&#x60;, &#x60;center&#x60;, &#x60;bottom-left&#x60;, &#x60;bottom-center&#x60;, &#x60;bottom-right&#x60;. | 
 **rotation** | **float32** | Degrees. | 
 **scale** | **float32** | Relative to the page width, 0 to 1. | 
 **text** | **string** | Text for a text mark; omit when sending an image or PDF. | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/pdf, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## Watermark

> *os.File Watermark(ctx).Files(files).Colour(colour).FontSize(fontSize).Opacity(opacity).OutputFilename(outputFilename).Pages(pages).Position(position).Rotation(rotation).Scale(scale).Text(text).Execute()

Add a watermark



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	files := []*os.File{"TODO"} // []*os.File | The PDF, and optionally an image or PDF to use as the mark.
	colour := "colour_example" // string | Hex colour such as `#ff0000`. Default `#808080`. (optional)
	fontSize := float32(3.4) // float32 | Size of a text mark in points. Default 24. (optional)
	opacity := float32(3.4) // float32 | 0 to 1. (optional)
	outputFilename := "outputFilename_example" // string |  (optional)
	pages := "pages_example" // string | Page selection such as `1-3,5`. (optional)
	position := "position_example" // string | `top-left`, `top-center`, `top-right`, `center`, `bottom-left`, `bottom-center`, `bottom-right`. (optional)
	rotation := float32(3.4) // float32 | Degrees. (optional)
	scale := float32(3.4) // float32 | Relative to the page width, 0 to 1. (optional)
	text := "text_example" // string | Text for a text mark; omit when sending an image or PDF. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.PdfAPI.Watermark(context.Background()).Files(files).Colour(colour).FontSize(fontSize).Opacity(opacity).OutputFilename(outputFilename).Pages(pages).Position(position).Rotation(rotation).Scale(scale).Text(text).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `PdfAPI.Watermark``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Watermark`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `PdfAPI.Watermark`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiWatermarkRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **files** | **[]*os.File** | The PDF, and optionally an image or PDF to use as the mark. | 
 **colour** | **string** | Hex colour such as &#x60;#ff0000&#x60;. Default &#x60;#808080&#x60;. | 
 **fontSize** | **float32** | Size of a text mark in points. Default 24. | 
 **opacity** | **float32** | 0 to 1. | 
 **outputFilename** | **string** |  | 
 **pages** | **string** | Page selection such as &#x60;1-3,5&#x60;. | 
 **position** | **string** | &#x60;top-left&#x60;, &#x60;top-center&#x60;, &#x60;top-right&#x60;, &#x60;center&#x60;, &#x60;bottom-left&#x60;, &#x60;bottom-center&#x60;, &#x60;bottom-right&#x60;. | 
 **rotation** | **float32** | Degrees. | 
 **scale** | **float32** | Relative to the page width, 0 to 1. | 
 **text** | **string** | Text for a text mark; omit when sending an image or PDF. | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/pdf, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)

