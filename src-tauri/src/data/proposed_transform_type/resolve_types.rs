// Instance of type
struct Info {
    id: InfoId,
    type_id: TypeId,
    tags: Vec<TagId>,
}

// Type which describes an Info classification
struct Type {
    type_id: TypeId,
    categories: Vec<CategoryId>,
}

// Main store house, behave like singleton.
struct DataStore {
    infos: HashMap<InfoId, Info>,
    types: HashMap<TypeId, Type>,
}

// ID definitions.
struct InfoId(Uuid);
struct TypeId(Uuid);
struct TagId(Uuid);

// Magic here, resolver for an id type
// in this way, we can make conversion types on the structs themselves by passing store by reference
trait ResolveOnId<T> {
    fn resolve(&self, data_store: &DataStore) -> T;
}
impl ResolveOnId<Info> for InfoId {
    fn resolve(&self, data_store: &DataStore) -> InfoId {
        let Self { id } = self;
        data_store.get(id)
    }
}

impl Info {
    pub fn generate(store: &DataStore) -> InfoTransformed {
        // Get types we need:
        let type_struct = self.type_id.resolve(store);

        // use resolved ids to get what we want...
    }
}
