// ***** We treat each id type as an entry point into accessing data from our Data Source
// -- This allows us to keep data store opaque, no need for getters and setters on struct itself
// -- and separating most access methods into struct away from struct itself
// -- Below is old description

// **** Restrict access to data store and separate resolving code from main Data Source
// -- by having each Id type access main datastore only and resolve itself via specific container
// -- Should also prevent having to make internal fields public on Data Source

pub trait ResolveIdOnSource {
    type DataType;
    type Source;

    fn resolve<'a>(&self, source: &'a Self::Source) -> Option<&'a Self::DataType>;
    fn resolve_mut<'a>(&self, source: &'a mut Self::Source) -> Option<&'a mut Self::DataType>;
}

pub trait AddIdOnSource {
    type DataType;
    type Source;

    fn add_to_source(&self, data: Self::DataType, source: &mut Self::Source);
}

// pub trait RemoveIdOnSource {
//     type DataType;
//     type Source;

//     fn remove_from_source(&self, source: &mut Self::Source) -> Result<(), ()>;
// }