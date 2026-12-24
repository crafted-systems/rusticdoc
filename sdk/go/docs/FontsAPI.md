# \FontsAPI

All URIs are relative to *http://localhost*

Method | HTTP request | Description
------------- | ------------- | -------------
[**DeleteFont**](FontsAPI.md#DeleteFont) | **Delete** /v1/fonts/{id} | Delete a font
[**List**](FontsAPI.md#List) | **Get** /v1/fonts | List fonts
[**Reload**](FontsAPI.md#Reload) | **Post** /v1/fonts/reload | Reload fonts
[**UploadFonts**](FontsAPI.md#UploadFonts) | **Post** /v1/fonts | Upload fonts



## DeleteFont

> DeleteFont(ctx, id).Execute()

Delete a font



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
	id := "id_example" // string | The font's id, from `GET /v1/fonts`

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	r, err := apiClient.FontsAPI.DeleteFont(context.Background(), id).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `FontsAPI.DeleteFont``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**id** | **string** | The font&#39;s id, from &#x60;GET /v1/fonts&#x60; | 

### Other Parameters

Other parameters are passed through a pointer to a apiDeleteFontRequest struct via the builder pattern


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


## List

> []FontSchema List(ctx).Execute()

List fonts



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

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.FontsAPI.List(context.Background()).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `FontsAPI.List``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `List`: []FontSchema
	fmt.Fprintf(os.Stdout, "Response from `FontsAPI.List`: %v\n", resp)
}
```

### Path Parameters

This endpoint does not need any parameter.

### Other Parameters

Other parameters are passed through a pointer to a apiListRequest struct via the builder pattern


### Return type

[**[]FontSchema**](FontSchema.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## Reload

> Reloaded Reload(ctx).Execute()

Reload fonts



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

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.FontsAPI.Reload(context.Background()).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `FontsAPI.Reload``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `Reload`: Reloaded
	fmt.Fprintf(os.Stdout, "Response from `FontsAPI.Reload`: %v\n", resp)
}
```

### Path Parameters

This endpoint does not need any parameter.

### Other Parameters

Other parameters are passed through a pointer to a apiReloadRequest struct via the builder pattern


### Return type

[**Reloaded**](Reloaded.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## UploadFonts

> FontsStored UploadFonts(ctx).File(file).Execute()

Upload fonts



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
	file := os.NewFile(1234, "some_file") // *os.File | A ZIP of TTF, OTF or TTC files, or one such file.

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.FontsAPI.UploadFonts(context.Background()).File(file).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `FontsAPI.UploadFonts``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `UploadFonts`: FontsStored
	fmt.Fprintf(os.Stdout, "Response from `FontsAPI.UploadFonts`: %v\n", resp)
}
```

### Path Parameters



### Other Parameters

Other parameters are passed through a pointer to a apiUploadFontsRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **file** | ***os.File** | A ZIP of TTF, OTF or TTC files, or one such file. | 

### Return type

[**FontsStored**](FontsStored.md)

### Authorization

[api_key](../README.md#api_key), [bearer](../README.md#bearer)

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)

