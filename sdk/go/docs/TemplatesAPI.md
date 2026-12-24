# \TemplatesAPI

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**DeleteAlias**](TemplatesAPI.md#DeleteAlias) | **Delete** /v1/aliases/{name} | Delete an alias
[**DeleteTemplate**](TemplatesAPI.md#DeleteTemplate) | **Delete** /v1/templates/{id} | Delete a template
[**DownloadTemplate**](TemplatesAPI.md#DownloadTemplate) | **Get** /v1/templates/{id}/content | Download a template
[**DraftVariables**](TemplatesAPI.md#DraftVariables) | **Post** /v1/templates/variables | List a file&#39;s variables
[**GetAlias**](TemplatesAPI.md#GetAlias) | **Get** /v1/aliases/{name} | Get an alias
[**GetTemplate**](TemplatesAPI.md#GetTemplate) | **Get** /v1/templates/{id} | Get a template
[**ListAliases**](TemplatesAPI.md#ListAliases) | **Get** /v1/aliases | List aliases
[**ListTemplates**](TemplatesAPI.md#ListTemplates) | **Get** /v1/templates | List templates
[**PreviewDraft**](TemplatesAPI.md#PreviewDraft) | **Post** /v1/templates/preview | Preview a file
[**PreviewTemplate**](TemplatesAPI.md#PreviewTemplate) | **Post** /v1/templates/{id}/preview | Preview a template
[**SetAlias**](TemplatesAPI.md#SetAlias) | **Put** /v1/aliases/{name} | Set an alias
[**TemplateVariables**](TemplatesAPI.md#TemplateVariables) | **Get** /v1/templates/{id}/variables | List a template&#39;s variables
[**UploadTemplate**](TemplatesAPI.md#UploadTemplate) | **Post** /v1/templates | Upload a template



## DeleteAlias

> DeleteAlias(ctx, name).Execute()

Delete an alias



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
	name := "name_example" // string | The alias

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	r, err := apiClient.TemplatesAPI.DeleteAlias(context.Background(), name).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `TemplatesAPI.DeleteAlias``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**name** | **string** | The alias | 

### Other Parameters

Other parameters are passed through a pointer to a apiDeleteAliasRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

 (empty response body)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## DeleteTemplate

> DeleteTemplate(ctx, id).Execute()

Delete a template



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
	id := "id_example" // string | The template's id

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	r, err := apiClient.TemplatesAPI.DeleteTemplate(context.Background(), id).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `TemplatesAPI.DeleteTemplate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**id** | **string** | The template&#39;s id | 

### Other Parameters

Other parameters are passed through a pointer to a apiDeleteTemplateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

 (empty response body)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## DownloadTemplate

> *os.File DownloadTemplate(ctx, id).Execute()

Download a template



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
	id := "id_example" // string | The template's id, or an alias as `name` or `name@version`

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.TemplatesAPI.DownloadTemplate(context.Background(), id).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `TemplatesAPI.DownloadTemplate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `DownloadTemplate`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `TemplatesAPI.DownloadTemplate`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**id** | **string** | The template&#39;s id, or an alias as &#x60;name&#x60; or &#x60;name@version&#x60; | 

### Other Parameters

Other parameters are passed through a pointer to a apiDownloadTemplateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/octet-stream, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## DraftVariables

> DraftVariables DraftVariables(ctx).Template(template).Execute()

List a file's variables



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
	template := os.NewFile(1234, "some_file") // *os.File | The template: Office, text, HTML or a PDF form.

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.TemplatesAPI.DraftVariables(context.Background()).Template(template).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `TemplatesAPI.DraftVariables``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `DraftVariables`: DraftVariables
	fmt.Fprintf(os.Stdout, "Response from `TemplatesAPI.DraftVariables`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiDraftVariablesRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **template** | ***os.File** | The template: Office, text, HTML or a PDF form. | 

### Return type

[**DraftVariables**](DraftVariables.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## GetAlias

> AliasHistorySchema GetAlias(ctx, name).Execute()

Get an alias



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
	name := "name_example" // string | The alias

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.TemplatesAPI.GetAlias(context.Background(), name).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `TemplatesAPI.GetAlias``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `GetAlias`: AliasHistorySchema
	fmt.Fprintf(os.Stdout, "Response from `TemplatesAPI.GetAlias`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**name** | **string** | The alias | 

### Other Parameters

Other parameters are passed through a pointer to a apiGetAliasRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

[**AliasHistorySchema**](AliasHistorySchema.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## GetTemplate

> TemplateSchema GetTemplate(ctx, id).Execute()

Get a template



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
	id := "id_example" // string | The template's id, or an alias as `name` or `name@version`

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.TemplatesAPI.GetTemplate(context.Background(), id).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `TemplatesAPI.GetTemplate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `GetTemplate`: TemplateSchema
	fmt.Fprintf(os.Stdout, "Response from `TemplatesAPI.GetTemplate`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**id** | **string** | The template&#39;s id, or an alias as &#x60;name&#x60; or &#x60;name@version&#x60; | 

### Other Parameters

Other parameters are passed through a pointer to a apiGetTemplateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

[**TemplateSchema**](TemplateSchema.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## ListAliases

> AliasList ListAliases(ctx).Limit(limit).Cursor(cursor).Execute()

List aliases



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
	limit := int32(56) // int32 | How many to return, up to 200. Default 50. (optional)
	cursor := "cursor_example" // string | `nextCursor` from the page before. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.TemplatesAPI.ListAliases(context.Background()).Limit(limit).Cursor(cursor).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `TemplatesAPI.ListAliases``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `ListAliases`: AliasList
	fmt.Fprintf(os.Stdout, "Response from `TemplatesAPI.ListAliases`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiListAliasesRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **limit** | **int32** | How many to return, up to 200. Default 50. | 
 **cursor** | **string** | &#x60;nextCursor&#x60; from the page before. | 

### Return type

[**AliasList**](AliasList.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## ListTemplates

> TemplateList ListTemplates(ctx).Limit(limit).Cursor(cursor).Execute()

List templates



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
	limit := int32(56) // int32 | How many to return, up to 200. Default 50. (optional)
	cursor := "cursor_example" // string | `nextCursor` from the page before. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.TemplatesAPI.ListTemplates(context.Background()).Limit(limit).Cursor(cursor).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `TemplatesAPI.ListTemplates``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `ListTemplates`: TemplateList
	fmt.Fprintf(os.Stdout, "Response from `TemplatesAPI.ListTemplates`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiListTemplatesRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **limit** | **int32** | How many to return, up to 200. Default 50. | 
 **cursor** | **string** | &#x60;nextCursor&#x60; from the page before. | 

### Return type

[**TemplateList**](TemplateList.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## PreviewDraft

> *os.File PreviewDraft(ctx).Template(template).AssetLibrary(assetLibrary).AssetLibraryHash(assetLibraryHash).TemplateCtx(templateCtx).Data(data).Dpi(dpi).FontLibrary(fontLibrary).FontLibraryHash(fontLibraryHash).HtmlEngine(htmlEngine).Page(page).Partials(partials).Width(width).Execute()

Preview a file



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
	template := os.NewFile(1234, "some_file") // *os.File | The template: Office, text, HTML or a PDF form.
	assetLibrary := os.NewFile(1234, "some_file") // *os.File | A ZIP of images and stylesheets the template may name, as on `/v1/render`. (optional)
	assetLibraryHash := "assetLibraryHash_example" // string | The hex SHA-256 of an `assetLibrary` this caller sent recently, in place of the file. (optional)
	templateCtx := TODO // interface{} | Visible as `ctx`, as JSON text. (optional)
	data := TODO // interface{} | Sample data the template sees as its root, as JSON text. (optional)
	dpi := int32(56) // int32 | Draw at this resolution, from 18 to 300, as large as the page is. An image may not pass 4000 pixels on a side. (optional)
	fontLibrary := os.NewFile(1234, "some_file") // *os.File | A ZIP of fonts the template may use, as on `/v1/render`. (optional)
	fontLibraryHash := "fontLibraryHash_example" // string | The hex SHA-256 of a `fontLibrary` this caller sent recently, in place of the file. (optional)
	htmlEngine := "htmlEngine_example" // string | What turns HTML into PDF: `fagus` (default) or `libreoffice`. (optional)
	page := int32(56) // int32 | The page to draw, from 1. Default 1. (optional)
	partials := []*os.File{"TODO"} // []*os.File | Text templates this one may `include`, `import` or `extends`, each found by its whole file name, folders included (`parts/footer.txt`). A name no part answers is looked up as a stored template's alias or id. Parts no template names are dropped. At most 64 partials and 4 MiB. (optional)
	width := int32(56) // int32 | The image's width in pixels, from 16 to 2000; the height follows the page. Default 800. Send this or `dpi`. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.TemplatesAPI.PreviewDraft(context.Background()).Template(template).AssetLibrary(assetLibrary).AssetLibraryHash(assetLibraryHash).TemplateCtx(templateCtx).Data(data).Dpi(dpi).FontLibrary(fontLibrary).FontLibraryHash(fontLibraryHash).HtmlEngine(htmlEngine).Page(page).Partials(partials).Width(width).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `TemplatesAPI.PreviewDraft``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `PreviewDraft`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `TemplatesAPI.PreviewDraft`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiPreviewDraftRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **template** | ***os.File** | The template: Office, text, HTML or a PDF form. | 
 **assetLibrary** | ***os.File** | A ZIP of images and stylesheets the template may name, as on &#x60;/v1/render&#x60;. | 
 **assetLibraryHash** | **string** | The hex SHA-256 of an &#x60;assetLibrary&#x60; this caller sent recently, in place of the file. | 
 **templateCtx** | [**interface{}**](interface{}.md) | Visible as &#x60;ctx&#x60;, as JSON text. | 
 **data** | [**interface{}**](interface{}.md) | Sample data the template sees as its root, as JSON text. | 
 **dpi** | **int32** | Draw at this resolution, from 18 to 300, as large as the page is. An image may not pass 4000 pixels on a side. | 
 **fontLibrary** | ***os.File** | A ZIP of fonts the template may use, as on &#x60;/v1/render&#x60;. | 
 **fontLibraryHash** | **string** | The hex SHA-256 of a &#x60;fontLibrary&#x60; this caller sent recently, in place of the file. | 
 **htmlEngine** | **string** | What turns HTML into PDF: &#x60;fagus&#x60; (default) or &#x60;libreoffice&#x60;. | 
 **page** | **int32** | The page to draw, from 1. Default 1. | 
 **partials** | **[]*os.File** | Text templates this one may &#x60;include&#x60;, &#x60;import&#x60; or &#x60;extends&#x60;, each found by its whole file name, folders included (&#x60;parts/footer.txt&#x60;). A name no part answers is looked up as a stored template&#39;s alias or id. Parts no template names are dropped. At most 64 partials and 4 MiB. | 
 **width** | **int32** | The image&#39;s width in pixels, from 16 to 2000; the height follows the page. Default 800. Send this or &#x60;dpi&#x60;. | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: image/png, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## PreviewTemplate

> *os.File PreviewTemplate(ctx, id).PreviewForm(previewForm).Execute()

Preview a template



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
	id := "id_example" // string | The template's id, or an alias as `name` or `name@version`
	previewForm := *openapiclient.NewPreviewForm() // PreviewForm | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.TemplatesAPI.PreviewTemplate(context.Background(), id).PreviewForm(previewForm).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `TemplatesAPI.PreviewTemplate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `PreviewTemplate`: *os.File
	fmt.Fprintf(os.Stdout, "Response from `TemplatesAPI.PreviewTemplate`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**id** | **string** | The template&#39;s id, or an alias as &#x60;name&#x60; or &#x60;name@version&#x60; | 

### Other Parameters

Other parameters are passed through a pointer to a apiPreviewTemplateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **previewForm** | [**PreviewForm**](PreviewForm.md) |  | 

### Return type

[***os.File**](*os.File.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: application/json, multipart/form-data
- **Accept**: image/png, application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## SetAlias

> AliasSchema SetAlias(ctx, name).AliasSet(aliasSet).Execute()

Set an alias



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
	name := "name_example" // string | The alias, such as `invoice`
	aliasSet := *openapiclient.NewAliasSet("01966f3e-7c1a-7d3c-9a44-1d2f5a6b7c8d") // AliasSet | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.TemplatesAPI.SetAlias(context.Background(), name).AliasSet(aliasSet).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `TemplatesAPI.SetAlias``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `SetAlias`: AliasSchema
	fmt.Fprintf(os.Stdout, "Response from `TemplatesAPI.SetAlias`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**name** | **string** | The alias, such as &#x60;invoice&#x60; | 

### Other Parameters

Other parameters are passed through a pointer to a apiSetAliasRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **aliasSet** | [**AliasSet**](AliasSet.md) |  | 

### Return type

[**AliasSchema**](AliasSchema.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: application/json, multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## TemplateVariables

> TemplateVariables TemplateVariables(ctx, id).Execute()

List a template's variables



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
	id := "id_example" // string | The template's id, or an alias as `name` or `name@version`

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.TemplatesAPI.TemplateVariables(context.Background(), id).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `TemplatesAPI.TemplateVariables``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `TemplateVariables`: TemplateVariables
	fmt.Fprintf(os.Stdout, "Response from `TemplatesAPI.TemplateVariables`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**id** | **string** | The template&#39;s id, or an alias as &#x60;name&#x60; or &#x60;name@version&#x60; | 

### Other Parameters

Other parameters are passed through a pointer to a apiTemplateVariablesRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

[**TemplateVariables**](TemplateVariables.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## UploadTemplate

> TemplateSchema UploadTemplate(ctx).Template(template).Name(name).Execute()

Upload a template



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
	template := os.NewFile(1234, "some_file") // *os.File | The template: DOCX, XLSX, PPTX, ODT, ODS, ODP, PDF or a text format.
	name := "name_example" // string | A name for it, in place of the file's. The extension stays the file's. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.TemplatesAPI.UploadTemplate(context.Background()).Template(template).Name(name).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `TemplatesAPI.UploadTemplate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `UploadTemplate`: TemplateSchema
	fmt.Fprintf(os.Stdout, "Response from `TemplatesAPI.UploadTemplate`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiUploadTemplateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **template** | ***os.File** | The template: DOCX, XLSX, PPTX, ODT, ODS, ODP, PDF or a text format. | 
 **name** | **string** | A name for it, in place of the file&#39;s. The extension stays the file&#39;s. | 

### Return type

[**TemplateSchema**](TemplateSchema.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)

