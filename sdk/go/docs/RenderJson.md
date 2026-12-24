# RenderJson

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**AssetLibraryHash** | Pointer to **NullableString** | The hex SHA-256 of an &#x60;assetLibrary&#x60; this caller sent recently in a multipart form. | [optional] 
**BatchName** | Pointer to **NullableString** | For &#x60;/v1/render/batch&#x60;: each file&#39;s name, as a template. | [optional] 
**Ctx** | Pointer to **interface{}** | The object visible as &#x60;ctx&#x60;. | [optional] 
**Currency** | Pointer to **NullableString** | The currency &#x60;currency&#x60; uses when given none, such as &#x60;EUR&#x60;. Wins over the template&#39;s. | [optional] 
**Data** | Pointer to **interface{}** | The object the template sees as its root. | [optional] 
**DownloadFrom** | Pointer to **[]map[string]interface{}** | URLs to fetch as further inputs, as on the multipart form. | [optional] 
**FontLibraryHash** | Pointer to **NullableString** | The hex SHA-256 of a &#x60;fontLibrary&#x60; this caller sent recently in a multipart form. | [optional] 
**HtmlEngine** | Pointer to **NullableString** | &#x60;fagus&#x60; (default) or &#x60;libreoffice&#x60;, for HTML. | [optional] 
**Keep** | Pointer to **NullableString** | What an Office template&#39;s result may keep of what rendering takes out, comma-separated: &#x60;macros&#x60;, &#x60;objects&#x60; (OLE objects and ActiveX controls), &#x60;externalLinks&#x60;, &#x60;privateLinks&#x60; (hyperlinks to private addresses), or &#x60;all&#x60;. Default: none of them. | [optional] 
**Lang** | Pointer to **NullableString** | The language, such as &#x60;fr&#x60;, &#x60;fr-CA&#x60; or &#x60;en-us&#x60;, in any case. It wins over the template&#39;s &#x60;lang&#x60;: it picks translations for &#x60;t&#x60;, and when CLDR has data for it, how &#x60;number&#x60;, &#x60;currency&#x60; and &#x60;date&#x60; write numbers, money and month names. | [optional] 
**Metadata** | Pointer to **interface{}** | Metadata fields for &#x60;metadata&#x60;. | [optional] 
**OutputFilename** | Pointer to **NullableString** | File name of the result, without extension. | [optional] 
**OwnerPassword** | Pointer to **NullableString** |  | [optional] 
**Pdfa** | Pointer to **NullableString** | PDF/A level for &#x60;pdfa&#x60;. | [optional] 
**SplitBy** | Pointer to **NullableString** | For &#x60;/v1/render/batch&#x60;: the array to render once per element. | [optional] 
**Steps** | Pointer to **[]string** | The steps in order, as a list or as comma-separated text. | [optional] 
**TemplateId** | **string** | The stored template: its id, or an alias as &#x60;name&#x60; or &#x60;name@version&#x60;. | 
**Timezone** | Pointer to **NullableString** | The time zone &#x60;date&#x60; shows moments in: an offset such as &#x60;+02:00&#x60;, or an IANA zone such as &#x60;Europe/Paris&#x60;. Wins over the template&#39;s. | [optional] 
**To** | Pointer to **NullableString** | Output format for &#x60;convert&#x60;: &#x60;pdf&#x60;, &#x60;docx&#x60;, &#x60;xlsx&#x60;, &#x60;pptx&#x60;, &#x60;odt&#x60;, &#x60;ods&#x60;, &#x60;odp&#x60;, &#x60;html&#x60; (images inside), &#x60;txt&#x60; or &#x60;eml&#x60; (an email ready to send). Default &#x60;pdf&#x60;. | [optional] 
**Translations** | Pointer to **map[string]interface{}** | Translations for &#x60;t&#x60;, by language, each a flat object of keys and texts. They win over the service&#39;s dictionaries and the template&#39;s own. At most 10,000 entries, keys of 256 bytes and texts of 16 KiB. | [optional] 
**UndefinedAsEmpty** | Pointer to **NullableBool** | &#x60;true&#x60; prints a value missing from the data as nothing. | [optional] 
**UserPassword** | Pointer to **NullableString** |  | [optional] 

## Methods

### NewRenderJson

`func NewRenderJson(templateId string, ) *RenderJson`

NewRenderJson instantiates a new RenderJson object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewRenderJsonWithDefaults

`func NewRenderJsonWithDefaults() *RenderJson`

NewRenderJsonWithDefaults instantiates a new RenderJson object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetAssetLibraryHash

`func (o *RenderJson) GetAssetLibraryHash() string`

GetAssetLibraryHash returns the AssetLibraryHash field if non-nil, zero value otherwise.

### GetAssetLibraryHashOk

`func (o *RenderJson) GetAssetLibraryHashOk() (*string, bool)`

GetAssetLibraryHashOk returns a tuple with the AssetLibraryHash field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAssetLibraryHash

`func (o *RenderJson) SetAssetLibraryHash(v string)`

SetAssetLibraryHash sets AssetLibraryHash field to given value.

### HasAssetLibraryHash

`func (o *RenderJson) HasAssetLibraryHash() bool`

HasAssetLibraryHash returns a boolean if a field has been set.

### SetAssetLibraryHashNil

`func (o *RenderJson) SetAssetLibraryHashNil(b bool)`

 SetAssetLibraryHashNil sets the value for AssetLibraryHash to be an explicit nil

### UnsetAssetLibraryHash
`func (o *RenderJson) UnsetAssetLibraryHash()`

UnsetAssetLibraryHash ensures that no value is present for AssetLibraryHash, not even an explicit nil
### GetBatchName

`func (o *RenderJson) GetBatchName() string`

GetBatchName returns the BatchName field if non-nil, zero value otherwise.

### GetBatchNameOk

`func (o *RenderJson) GetBatchNameOk() (*string, bool)`

GetBatchNameOk returns a tuple with the BatchName field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetBatchName

`func (o *RenderJson) SetBatchName(v string)`

SetBatchName sets BatchName field to given value.

### HasBatchName

`func (o *RenderJson) HasBatchName() bool`

HasBatchName returns a boolean if a field has been set.

### SetBatchNameNil

`func (o *RenderJson) SetBatchNameNil(b bool)`

 SetBatchNameNil sets the value for BatchName to be an explicit nil

### UnsetBatchName
`func (o *RenderJson) UnsetBatchName()`

UnsetBatchName ensures that no value is present for BatchName, not even an explicit nil
### GetCtx

`func (o *RenderJson) GetCtx() interface{}`

GetCtx returns the Ctx field if non-nil, zero value otherwise.

### GetCtxOk

`func (o *RenderJson) GetCtxOk() (*interface{}, bool)`

GetCtxOk returns a tuple with the Ctx field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCtx

`func (o *RenderJson) SetCtx(v interface{})`

SetCtx sets Ctx field to given value.

### HasCtx

`func (o *RenderJson) HasCtx() bool`

HasCtx returns a boolean if a field has been set.

### SetCtxNil

`func (o *RenderJson) SetCtxNil(b bool)`

 SetCtxNil sets the value for Ctx to be an explicit nil

### UnsetCtx
`func (o *RenderJson) UnsetCtx()`

UnsetCtx ensures that no value is present for Ctx, not even an explicit nil
### GetCurrency

`func (o *RenderJson) GetCurrency() string`

GetCurrency returns the Currency field if non-nil, zero value otherwise.

### GetCurrencyOk

`func (o *RenderJson) GetCurrencyOk() (*string, bool)`

GetCurrencyOk returns a tuple with the Currency field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCurrency

`func (o *RenderJson) SetCurrency(v string)`

SetCurrency sets Currency field to given value.

### HasCurrency

`func (o *RenderJson) HasCurrency() bool`

HasCurrency returns a boolean if a field has been set.

### SetCurrencyNil

`func (o *RenderJson) SetCurrencyNil(b bool)`

 SetCurrencyNil sets the value for Currency to be an explicit nil

### UnsetCurrency
`func (o *RenderJson) UnsetCurrency()`

UnsetCurrency ensures that no value is present for Currency, not even an explicit nil
### GetData

`func (o *RenderJson) GetData() interface{}`

GetData returns the Data field if non-nil, zero value otherwise.

### GetDataOk

`func (o *RenderJson) GetDataOk() (*interface{}, bool)`

GetDataOk returns a tuple with the Data field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetData

`func (o *RenderJson) SetData(v interface{})`

SetData sets Data field to given value.

### HasData

`func (o *RenderJson) HasData() bool`

HasData returns a boolean if a field has been set.

### SetDataNil

`func (o *RenderJson) SetDataNil(b bool)`

 SetDataNil sets the value for Data to be an explicit nil

### UnsetData
`func (o *RenderJson) UnsetData()`

UnsetData ensures that no value is present for Data, not even an explicit nil
### GetDownloadFrom

`func (o *RenderJson) GetDownloadFrom() []map[string]interface{}`

GetDownloadFrom returns the DownloadFrom field if non-nil, zero value otherwise.

### GetDownloadFromOk

`func (o *RenderJson) GetDownloadFromOk() (*[]map[string]interface{}, bool)`

GetDownloadFromOk returns a tuple with the DownloadFrom field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDownloadFrom

`func (o *RenderJson) SetDownloadFrom(v []map[string]interface{})`

SetDownloadFrom sets DownloadFrom field to given value.

### HasDownloadFrom

`func (o *RenderJson) HasDownloadFrom() bool`

HasDownloadFrom returns a boolean if a field has been set.

### SetDownloadFromNil

`func (o *RenderJson) SetDownloadFromNil(b bool)`

 SetDownloadFromNil sets the value for DownloadFrom to be an explicit nil

### UnsetDownloadFrom
`func (o *RenderJson) UnsetDownloadFrom()`

UnsetDownloadFrom ensures that no value is present for DownloadFrom, not even an explicit nil
### GetFontLibraryHash

`func (o *RenderJson) GetFontLibraryHash() string`

GetFontLibraryHash returns the FontLibraryHash field if non-nil, zero value otherwise.

### GetFontLibraryHashOk

`func (o *RenderJson) GetFontLibraryHashOk() (*string, bool)`

GetFontLibraryHashOk returns a tuple with the FontLibraryHash field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFontLibraryHash

`func (o *RenderJson) SetFontLibraryHash(v string)`

SetFontLibraryHash sets FontLibraryHash field to given value.

### HasFontLibraryHash

`func (o *RenderJson) HasFontLibraryHash() bool`

HasFontLibraryHash returns a boolean if a field has been set.

### SetFontLibraryHashNil

`func (o *RenderJson) SetFontLibraryHashNil(b bool)`

 SetFontLibraryHashNil sets the value for FontLibraryHash to be an explicit nil

### UnsetFontLibraryHash
`func (o *RenderJson) UnsetFontLibraryHash()`

UnsetFontLibraryHash ensures that no value is present for FontLibraryHash, not even an explicit nil
### GetHtmlEngine

`func (o *RenderJson) GetHtmlEngine() string`

GetHtmlEngine returns the HtmlEngine field if non-nil, zero value otherwise.

### GetHtmlEngineOk

`func (o *RenderJson) GetHtmlEngineOk() (*string, bool)`

GetHtmlEngineOk returns a tuple with the HtmlEngine field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetHtmlEngine

`func (o *RenderJson) SetHtmlEngine(v string)`

SetHtmlEngine sets HtmlEngine field to given value.

### HasHtmlEngine

`func (o *RenderJson) HasHtmlEngine() bool`

HasHtmlEngine returns a boolean if a field has been set.

### SetHtmlEngineNil

`func (o *RenderJson) SetHtmlEngineNil(b bool)`

 SetHtmlEngineNil sets the value for HtmlEngine to be an explicit nil

### UnsetHtmlEngine
`func (o *RenderJson) UnsetHtmlEngine()`

UnsetHtmlEngine ensures that no value is present for HtmlEngine, not even an explicit nil
### GetKeep

`func (o *RenderJson) GetKeep() string`

GetKeep returns the Keep field if non-nil, zero value otherwise.

### GetKeepOk

`func (o *RenderJson) GetKeepOk() (*string, bool)`

GetKeepOk returns a tuple with the Keep field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetKeep

`func (o *RenderJson) SetKeep(v string)`

SetKeep sets Keep field to given value.

### HasKeep

`func (o *RenderJson) HasKeep() bool`

HasKeep returns a boolean if a field has been set.

### SetKeepNil

`func (o *RenderJson) SetKeepNil(b bool)`

 SetKeepNil sets the value for Keep to be an explicit nil

### UnsetKeep
`func (o *RenderJson) UnsetKeep()`

UnsetKeep ensures that no value is present for Keep, not even an explicit nil
### GetLang

`func (o *RenderJson) GetLang() string`

GetLang returns the Lang field if non-nil, zero value otherwise.

### GetLangOk

`func (o *RenderJson) GetLangOk() (*string, bool)`

GetLangOk returns a tuple with the Lang field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetLang

`func (o *RenderJson) SetLang(v string)`

SetLang sets Lang field to given value.

### HasLang

`func (o *RenderJson) HasLang() bool`

HasLang returns a boolean if a field has been set.

### SetLangNil

`func (o *RenderJson) SetLangNil(b bool)`

 SetLangNil sets the value for Lang to be an explicit nil

### UnsetLang
`func (o *RenderJson) UnsetLang()`

UnsetLang ensures that no value is present for Lang, not even an explicit nil
### GetMetadata

`func (o *RenderJson) GetMetadata() interface{}`

GetMetadata returns the Metadata field if non-nil, zero value otherwise.

### GetMetadataOk

`func (o *RenderJson) GetMetadataOk() (*interface{}, bool)`

GetMetadataOk returns a tuple with the Metadata field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMetadata

`func (o *RenderJson) SetMetadata(v interface{})`

SetMetadata sets Metadata field to given value.

### HasMetadata

`func (o *RenderJson) HasMetadata() bool`

HasMetadata returns a boolean if a field has been set.

### SetMetadataNil

`func (o *RenderJson) SetMetadataNil(b bool)`

 SetMetadataNil sets the value for Metadata to be an explicit nil

### UnsetMetadata
`func (o *RenderJson) UnsetMetadata()`

UnsetMetadata ensures that no value is present for Metadata, not even an explicit nil
### GetOutputFilename

`func (o *RenderJson) GetOutputFilename() string`

GetOutputFilename returns the OutputFilename field if non-nil, zero value otherwise.

### GetOutputFilenameOk

`func (o *RenderJson) GetOutputFilenameOk() (*string, bool)`

GetOutputFilenameOk returns a tuple with the OutputFilename field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetOutputFilename

`func (o *RenderJson) SetOutputFilename(v string)`

SetOutputFilename sets OutputFilename field to given value.

### HasOutputFilename

`func (o *RenderJson) HasOutputFilename() bool`

HasOutputFilename returns a boolean if a field has been set.

### SetOutputFilenameNil

`func (o *RenderJson) SetOutputFilenameNil(b bool)`

 SetOutputFilenameNil sets the value for OutputFilename to be an explicit nil

### UnsetOutputFilename
`func (o *RenderJson) UnsetOutputFilename()`

UnsetOutputFilename ensures that no value is present for OutputFilename, not even an explicit nil
### GetOwnerPassword

`func (o *RenderJson) GetOwnerPassword() string`

GetOwnerPassword returns the OwnerPassword field if non-nil, zero value otherwise.

### GetOwnerPasswordOk

`func (o *RenderJson) GetOwnerPasswordOk() (*string, bool)`

GetOwnerPasswordOk returns a tuple with the OwnerPassword field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetOwnerPassword

`func (o *RenderJson) SetOwnerPassword(v string)`

SetOwnerPassword sets OwnerPassword field to given value.

### HasOwnerPassword

`func (o *RenderJson) HasOwnerPassword() bool`

HasOwnerPassword returns a boolean if a field has been set.

### SetOwnerPasswordNil

`func (o *RenderJson) SetOwnerPasswordNil(b bool)`

 SetOwnerPasswordNil sets the value for OwnerPassword to be an explicit nil

### UnsetOwnerPassword
`func (o *RenderJson) UnsetOwnerPassword()`

UnsetOwnerPassword ensures that no value is present for OwnerPassword, not even an explicit nil
### GetPdfa

`func (o *RenderJson) GetPdfa() string`

GetPdfa returns the Pdfa field if non-nil, zero value otherwise.

### GetPdfaOk

`func (o *RenderJson) GetPdfaOk() (*string, bool)`

GetPdfaOk returns a tuple with the Pdfa field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPdfa

`func (o *RenderJson) SetPdfa(v string)`

SetPdfa sets Pdfa field to given value.

### HasPdfa

`func (o *RenderJson) HasPdfa() bool`

HasPdfa returns a boolean if a field has been set.

### SetPdfaNil

`func (o *RenderJson) SetPdfaNil(b bool)`

 SetPdfaNil sets the value for Pdfa to be an explicit nil

### UnsetPdfa
`func (o *RenderJson) UnsetPdfa()`

UnsetPdfa ensures that no value is present for Pdfa, not even an explicit nil
### GetSplitBy

`func (o *RenderJson) GetSplitBy() string`

GetSplitBy returns the SplitBy field if non-nil, zero value otherwise.

### GetSplitByOk

`func (o *RenderJson) GetSplitByOk() (*string, bool)`

GetSplitByOk returns a tuple with the SplitBy field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSplitBy

`func (o *RenderJson) SetSplitBy(v string)`

SetSplitBy sets SplitBy field to given value.

### HasSplitBy

`func (o *RenderJson) HasSplitBy() bool`

HasSplitBy returns a boolean if a field has been set.

### SetSplitByNil

`func (o *RenderJson) SetSplitByNil(b bool)`

 SetSplitByNil sets the value for SplitBy to be an explicit nil

### UnsetSplitBy
`func (o *RenderJson) UnsetSplitBy()`

UnsetSplitBy ensures that no value is present for SplitBy, not even an explicit nil
### GetSteps

`func (o *RenderJson) GetSteps() []string`

GetSteps returns the Steps field if non-nil, zero value otherwise.

### GetStepsOk

`func (o *RenderJson) GetStepsOk() (*[]string, bool)`

GetStepsOk returns a tuple with the Steps field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSteps

`func (o *RenderJson) SetSteps(v []string)`

SetSteps sets Steps field to given value.

### HasSteps

`func (o *RenderJson) HasSteps() bool`

HasSteps returns a boolean if a field has been set.

### SetStepsNil

`func (o *RenderJson) SetStepsNil(b bool)`

 SetStepsNil sets the value for Steps to be an explicit nil

### UnsetSteps
`func (o *RenderJson) UnsetSteps()`

UnsetSteps ensures that no value is present for Steps, not even an explicit nil
### GetTemplateId

`func (o *RenderJson) GetTemplateId() string`

GetTemplateId returns the TemplateId field if non-nil, zero value otherwise.

### GetTemplateIdOk

`func (o *RenderJson) GetTemplateIdOk() (*string, bool)`

GetTemplateIdOk returns a tuple with the TemplateId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTemplateId

`func (o *RenderJson) SetTemplateId(v string)`

SetTemplateId sets TemplateId field to given value.


### GetTimezone

`func (o *RenderJson) GetTimezone() string`

GetTimezone returns the Timezone field if non-nil, zero value otherwise.

### GetTimezoneOk

`func (o *RenderJson) GetTimezoneOk() (*string, bool)`

GetTimezoneOk returns a tuple with the Timezone field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTimezone

`func (o *RenderJson) SetTimezone(v string)`

SetTimezone sets Timezone field to given value.

### HasTimezone

`func (o *RenderJson) HasTimezone() bool`

HasTimezone returns a boolean if a field has been set.

### SetTimezoneNil

`func (o *RenderJson) SetTimezoneNil(b bool)`

 SetTimezoneNil sets the value for Timezone to be an explicit nil

### UnsetTimezone
`func (o *RenderJson) UnsetTimezone()`

UnsetTimezone ensures that no value is present for Timezone, not even an explicit nil
### GetTo

`func (o *RenderJson) GetTo() string`

GetTo returns the To field if non-nil, zero value otherwise.

### GetToOk

`func (o *RenderJson) GetToOk() (*string, bool)`

GetToOk returns a tuple with the To field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTo

`func (o *RenderJson) SetTo(v string)`

SetTo sets To field to given value.

### HasTo

`func (o *RenderJson) HasTo() bool`

HasTo returns a boolean if a field has been set.

### SetToNil

`func (o *RenderJson) SetToNil(b bool)`

 SetToNil sets the value for To to be an explicit nil

### UnsetTo
`func (o *RenderJson) UnsetTo()`

UnsetTo ensures that no value is present for To, not even an explicit nil
### GetTranslations

`func (o *RenderJson) GetTranslations() map[string]interface{}`

GetTranslations returns the Translations field if non-nil, zero value otherwise.

### GetTranslationsOk

`func (o *RenderJson) GetTranslationsOk() (*map[string]interface{}, bool)`

GetTranslationsOk returns a tuple with the Translations field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTranslations

`func (o *RenderJson) SetTranslations(v map[string]interface{})`

SetTranslations sets Translations field to given value.

### HasTranslations

`func (o *RenderJson) HasTranslations() bool`

HasTranslations returns a boolean if a field has been set.

### SetTranslationsNil

`func (o *RenderJson) SetTranslationsNil(b bool)`

 SetTranslationsNil sets the value for Translations to be an explicit nil

### UnsetTranslations
`func (o *RenderJson) UnsetTranslations()`

UnsetTranslations ensures that no value is present for Translations, not even an explicit nil
### GetUndefinedAsEmpty

`func (o *RenderJson) GetUndefinedAsEmpty() bool`

GetUndefinedAsEmpty returns the UndefinedAsEmpty field if non-nil, zero value otherwise.

### GetUndefinedAsEmptyOk

`func (o *RenderJson) GetUndefinedAsEmptyOk() (*bool, bool)`

GetUndefinedAsEmptyOk returns a tuple with the UndefinedAsEmpty field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetUndefinedAsEmpty

`func (o *RenderJson) SetUndefinedAsEmpty(v bool)`

SetUndefinedAsEmpty sets UndefinedAsEmpty field to given value.

### HasUndefinedAsEmpty

`func (o *RenderJson) HasUndefinedAsEmpty() bool`

HasUndefinedAsEmpty returns a boolean if a field has been set.

### SetUndefinedAsEmptyNil

`func (o *RenderJson) SetUndefinedAsEmptyNil(b bool)`

 SetUndefinedAsEmptyNil sets the value for UndefinedAsEmpty to be an explicit nil

### UnsetUndefinedAsEmpty
`func (o *RenderJson) UnsetUndefinedAsEmpty()`

UnsetUndefinedAsEmpty ensures that no value is present for UndefinedAsEmpty, not even an explicit nil
### GetUserPassword

`func (o *RenderJson) GetUserPassword() string`

GetUserPassword returns the UserPassword field if non-nil, zero value otherwise.

### GetUserPasswordOk

`func (o *RenderJson) GetUserPasswordOk() (*string, bool)`

GetUserPasswordOk returns a tuple with the UserPassword field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetUserPassword

`func (o *RenderJson) SetUserPassword(v string)`

SetUserPassword sets UserPassword field to given value.

### HasUserPassword

`func (o *RenderJson) HasUserPassword() bool`

HasUserPassword returns a boolean if a field has been set.

### SetUserPasswordNil

`func (o *RenderJson) SetUserPasswordNil(b bool)`

 SetUserPasswordNil sets the value for UserPassword to be an explicit nil

### UnsetUserPassword
`func (o *RenderJson) UnsetUserPassword()`

UnsetUserPassword ensures that no value is present for UserPassword, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


