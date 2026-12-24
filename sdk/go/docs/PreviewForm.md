# PreviewForm

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**AssetLibrary** | Pointer to ***os.File** | A ZIP of images and stylesheets the template may name, as on &#x60;/v1/render&#x60;. Multipart only. | [optional] 
**AssetLibraryHash** | Pointer to **NullableString** | The hex SHA-256 of an &#x60;assetLibrary&#x60; this caller sent recently, in place of the file. | [optional] 
**Ctx** | Pointer to **interface{}** | Visible as &#x60;ctx&#x60;. | [optional] 
**Data** | Pointer to **interface{}** | Sample data the template sees as its root. | [optional] 
**Dpi** | Pointer to **NullableInt32** | Draw at this resolution, from 18 to 300, as large as the page is. An image may not pass 4000 pixels on a side. | [optional] 
**FontLibrary** | Pointer to ***os.File** | A ZIP of fonts the template may use, as on &#x60;/v1/render&#x60;. Multipart only. | [optional] 
**FontLibraryHash** | Pointer to **NullableString** | The hex SHA-256 of a &#x60;fontLibrary&#x60; this caller sent recently, in place of the file. | [optional] 
**HtmlEngine** | Pointer to **NullableString** | What turns HTML into PDF: &#x60;fagus&#x60; (default) or &#x60;libreoffice&#x60;. | [optional] 
**Page** | Pointer to **NullableInt32** | The page to draw, from 1. Default 1. | [optional] 
**Width** | Pointer to **NullableInt32** | The image&#39;s width in pixels, from 16 to 2000; the height follows the page. Default 800. Send this or &#x60;dpi&#x60;. | [optional] 

## Methods

### NewPreviewForm

`func NewPreviewForm() *PreviewForm`

NewPreviewForm instantiates a new PreviewForm object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewPreviewFormWithDefaults

`func NewPreviewFormWithDefaults() *PreviewForm`

NewPreviewFormWithDefaults instantiates a new PreviewForm object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetAssetLibrary

`func (o *PreviewForm) GetAssetLibrary() *os.File`

GetAssetLibrary returns the AssetLibrary field if non-nil, zero value otherwise.

### GetAssetLibraryOk

`func (o *PreviewForm) GetAssetLibraryOk() (**os.File, bool)`

GetAssetLibraryOk returns a tuple with the AssetLibrary field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAssetLibrary

`func (o *PreviewForm) SetAssetLibrary(v *os.File)`

SetAssetLibrary sets AssetLibrary field to given value.

### HasAssetLibrary

`func (o *PreviewForm) HasAssetLibrary() bool`

HasAssetLibrary returns a boolean if a field has been set.

### GetAssetLibraryHash

`func (o *PreviewForm) GetAssetLibraryHash() string`

GetAssetLibraryHash returns the AssetLibraryHash field if non-nil, zero value otherwise.

### GetAssetLibraryHashOk

`func (o *PreviewForm) GetAssetLibraryHashOk() (*string, bool)`

GetAssetLibraryHashOk returns a tuple with the AssetLibraryHash field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAssetLibraryHash

`func (o *PreviewForm) SetAssetLibraryHash(v string)`

SetAssetLibraryHash sets AssetLibraryHash field to given value.

### HasAssetLibraryHash

`func (o *PreviewForm) HasAssetLibraryHash() bool`

HasAssetLibraryHash returns a boolean if a field has been set.

### SetAssetLibraryHashNil

`func (o *PreviewForm) SetAssetLibraryHashNil(b bool)`

 SetAssetLibraryHashNil sets the value for AssetLibraryHash to be an explicit nil

### UnsetAssetLibraryHash
`func (o *PreviewForm) UnsetAssetLibraryHash()`

UnsetAssetLibraryHash ensures that no value is present for AssetLibraryHash, not even an explicit nil
### GetCtx

`func (o *PreviewForm) GetCtx() interface{}`

GetCtx returns the Ctx field if non-nil, zero value otherwise.

### GetCtxOk

`func (o *PreviewForm) GetCtxOk() (*interface{}, bool)`

GetCtxOk returns a tuple with the Ctx field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCtx

`func (o *PreviewForm) SetCtx(v interface{})`

SetCtx sets Ctx field to given value.

### HasCtx

`func (o *PreviewForm) HasCtx() bool`

HasCtx returns a boolean if a field has been set.

### SetCtxNil

`func (o *PreviewForm) SetCtxNil(b bool)`

 SetCtxNil sets the value for Ctx to be an explicit nil

### UnsetCtx
`func (o *PreviewForm) UnsetCtx()`

UnsetCtx ensures that no value is present for Ctx, not even an explicit nil
### GetData

`func (o *PreviewForm) GetData() interface{}`

GetData returns the Data field if non-nil, zero value otherwise.

### GetDataOk

`func (o *PreviewForm) GetDataOk() (*interface{}, bool)`

GetDataOk returns a tuple with the Data field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetData

`func (o *PreviewForm) SetData(v interface{})`

SetData sets Data field to given value.

### HasData

`func (o *PreviewForm) HasData() bool`

HasData returns a boolean if a field has been set.

### SetDataNil

`func (o *PreviewForm) SetDataNil(b bool)`

 SetDataNil sets the value for Data to be an explicit nil

### UnsetData
`func (o *PreviewForm) UnsetData()`

UnsetData ensures that no value is present for Data, not even an explicit nil
### GetDpi

`func (o *PreviewForm) GetDpi() int32`

GetDpi returns the Dpi field if non-nil, zero value otherwise.

### GetDpiOk

`func (o *PreviewForm) GetDpiOk() (*int32, bool)`

GetDpiOk returns a tuple with the Dpi field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDpi

`func (o *PreviewForm) SetDpi(v int32)`

SetDpi sets Dpi field to given value.

### HasDpi

`func (o *PreviewForm) HasDpi() bool`

HasDpi returns a boolean if a field has been set.

### SetDpiNil

`func (o *PreviewForm) SetDpiNil(b bool)`

 SetDpiNil sets the value for Dpi to be an explicit nil

### UnsetDpi
`func (o *PreviewForm) UnsetDpi()`

UnsetDpi ensures that no value is present for Dpi, not even an explicit nil
### GetFontLibrary

`func (o *PreviewForm) GetFontLibrary() *os.File`

GetFontLibrary returns the FontLibrary field if non-nil, zero value otherwise.

### GetFontLibraryOk

`func (o *PreviewForm) GetFontLibraryOk() (**os.File, bool)`

GetFontLibraryOk returns a tuple with the FontLibrary field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFontLibrary

`func (o *PreviewForm) SetFontLibrary(v *os.File)`

SetFontLibrary sets FontLibrary field to given value.

### HasFontLibrary

`func (o *PreviewForm) HasFontLibrary() bool`

HasFontLibrary returns a boolean if a field has been set.

### GetFontLibraryHash

`func (o *PreviewForm) GetFontLibraryHash() string`

GetFontLibraryHash returns the FontLibraryHash field if non-nil, zero value otherwise.

### GetFontLibraryHashOk

`func (o *PreviewForm) GetFontLibraryHashOk() (*string, bool)`

GetFontLibraryHashOk returns a tuple with the FontLibraryHash field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFontLibraryHash

`func (o *PreviewForm) SetFontLibraryHash(v string)`

SetFontLibraryHash sets FontLibraryHash field to given value.

### HasFontLibraryHash

`func (o *PreviewForm) HasFontLibraryHash() bool`

HasFontLibraryHash returns a boolean if a field has been set.

### SetFontLibraryHashNil

`func (o *PreviewForm) SetFontLibraryHashNil(b bool)`

 SetFontLibraryHashNil sets the value for FontLibraryHash to be an explicit nil

### UnsetFontLibraryHash
`func (o *PreviewForm) UnsetFontLibraryHash()`

UnsetFontLibraryHash ensures that no value is present for FontLibraryHash, not even an explicit nil
### GetHtmlEngine

`func (o *PreviewForm) GetHtmlEngine() string`

GetHtmlEngine returns the HtmlEngine field if non-nil, zero value otherwise.

### GetHtmlEngineOk

`func (o *PreviewForm) GetHtmlEngineOk() (*string, bool)`

GetHtmlEngineOk returns a tuple with the HtmlEngine field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetHtmlEngine

`func (o *PreviewForm) SetHtmlEngine(v string)`

SetHtmlEngine sets HtmlEngine field to given value.

### HasHtmlEngine

`func (o *PreviewForm) HasHtmlEngine() bool`

HasHtmlEngine returns a boolean if a field has been set.

### SetHtmlEngineNil

`func (o *PreviewForm) SetHtmlEngineNil(b bool)`

 SetHtmlEngineNil sets the value for HtmlEngine to be an explicit nil

### UnsetHtmlEngine
`func (o *PreviewForm) UnsetHtmlEngine()`

UnsetHtmlEngine ensures that no value is present for HtmlEngine, not even an explicit nil
### GetPage

`func (o *PreviewForm) GetPage() int32`

GetPage returns the Page field if non-nil, zero value otherwise.

### GetPageOk

`func (o *PreviewForm) GetPageOk() (*int32, bool)`

GetPageOk returns a tuple with the Page field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPage

`func (o *PreviewForm) SetPage(v int32)`

SetPage sets Page field to given value.

### HasPage

`func (o *PreviewForm) HasPage() bool`

HasPage returns a boolean if a field has been set.

### SetPageNil

`func (o *PreviewForm) SetPageNil(b bool)`

 SetPageNil sets the value for Page to be an explicit nil

### UnsetPage
`func (o *PreviewForm) UnsetPage()`

UnsetPage ensures that no value is present for Page, not even an explicit nil
### GetWidth

`func (o *PreviewForm) GetWidth() int32`

GetWidth returns the Width field if non-nil, zero value otherwise.

### GetWidthOk

`func (o *PreviewForm) GetWidthOk() (*int32, bool)`

GetWidthOk returns a tuple with the Width field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetWidth

`func (o *PreviewForm) SetWidth(v int32)`

SetWidth sets Width field to given value.

### HasWidth

`func (o *PreviewForm) HasWidth() bool`

HasWidth returns a boolean if a field has been set.

### SetWidthNil

`func (o *PreviewForm) SetWidthNil(b bool)`

 SetWidthNil sets the value for Width to be an explicit nil

### UnsetWidth
`func (o *PreviewForm) UnsetWidth()`

UnsetWidth ensures that no value is present for Width, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


